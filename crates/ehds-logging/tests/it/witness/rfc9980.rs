// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The witness's RFC 9980 proof check: a checkpoint signed with an
//! ML-DSA-65+Ed25519 key of its system is held, and a classical signature,
//! a composite signature with either component broken, a changed member and
//! a system with no certificates are each refused. Every key is generated
//! for the test.

use std::sync::Arc;

use ehds_logging::witness::rfc9980::{Rfc9980Proofs, Rfc9980Refusal};
use ehds_logging::witness::{DepositError, Deposited, SystemId, Witness};
use ferrohealth_openpgp_pq::encoding::{Encoding, encode};
use ferrohealth_openpgp_pq::error::Error as OpenPgpError;
use ferrohealth_openpgp_pq::key::{Key, Signer};
use ferrohealth_openpgp_pq::mode::Mode;
use openehr_rm::draft::access_log::access_log::access_log_checkpoint::AccessLogCheckpoint;
use openehr_rm::v1_2::common::change_control::canonical_serializer_impl::canonical_object_without;
use pgp::composed::{DetachedSignature, KeyType, SecretKeyParamsBuilder};
use pgp::crypto::hash::HashAlgorithm;
use pgp::types::{KeyVersion, Password};
use serde_json::json;

use super::{Memory, SYSTEM, cdr, witness};

/// The octets of the ML-DSA-65 component signature, the last field of an
/// algorithm 30 signature packet (RFC 9980 §5.3.1).
const ML_DSA_65_SIGNATURE: usize = 3309;
/// The octets of the Ed25519 component signature, just before it.
const ED25519_SIGNATURE: usize = 64;

/// The checkpoint of `system` at `sequence`, with an empty proof.
#[expect(
    clippy::disallowed_types,
    reason = "the test's fixtures and wire assertions are JSON"
)]
fn unsigned(system: &str, sequence: i64) -> AccessLogCheckpoint {
    serde_json::from_value(json!({
        "_type": "ACCESS_LOG_CHECKPOINT", "system_id": system,
        "sequence": sequence, "digest": "aa11", "algorithm": "SHA-256",
        "time_sealed": { "_type": "DV_DATE_TIME", "value": "2026-12-03T09:59:30Z" },
        "signer": { "_type": "PARTY_IDENTIFIED", "name": "Example Hospital" },
        "proof": ""
    }))
    .unwrap()
}

/// The bytes a recording system signs: the RFC 8785 canonical form of
/// `checkpoint` without its proof.
fn signed_form(checkpoint: &AccessLogCheckpoint) -> String {
    canonical_object_without(checkpoint, &["proof"]).unwrap()
}

/// `checkpoint` with `proof` set, as the JSON a deposit carries.
fn with_proof(mut checkpoint: AccessLogCheckpoint, proof: &DetachedSignature) -> Vec<u8> {
    let armored = encode(std::slice::from_ref(proof), Encoding::Armored).unwrap();
    checkpoint.proof = String::from_utf8(armored).unwrap();
    serde_json::to_vec(&checkpoint).unwrap()
}

/// A fresh ML-DSA-65+Ed25519 key, and its signer.
fn composite() -> (Key, Signer) {
    let key = Key::generate(&["Example Hospital <cdr@example.org>"]).unwrap();
    let signer = key.unlock(&Password::empty()).unwrap();
    (key, signer)
}

/// `checkpoint` signed by `signer`, as the JSON a deposit carries.
fn signed_by(signer: &Signer, checkpoint: AccessLogCheckpoint) -> Vec<u8> {
    let signature = signer
        .sign(signed_form(&checkpoint).as_bytes(), Mode::Binary)
        .unwrap();
    with_proof(checkpoint, &signature)
}

/// A witness of `SYSTEM` that trusts `key`'s certificate for it.
fn trusting(keys: &[&Key]) -> Witness<Memory> {
    let proofs = Rfc9980Proofs::new().trust(
        SystemId::new(SYSTEM),
        keys.iter().map(|key| key.certificate().clone()),
    );
    witness(Memory::default()).with_proof_check(Arc::new(proofs))
}

/// Why the proof check refused `body`, which must be refused.
async fn refusal(witness: &Witness<Memory>, body: &[u8]) -> Rfc9980Refusal {
    let Err(DepositError::ProofRefused(refused)) = witness.deposit(&cdr(), body).await else {
        panic!("the deposit is refused for its proof");
    };
    match refused.0.downcast::<Rfc9980Refusal>() {
        Ok(refusal) => *refusal,
        Err(other) => panic!("another check refused it: {other}"),
    }
}

/// The checkpoint `signer` signs, its signature with one octet flipped
/// `from_end` octets before the end of its packet.
fn broken(signer: &Signer, checkpoint: AccessLogCheckpoint, from_end: usize) -> Vec<u8> {
    let signature = signer
        .sign(signed_form(&checkpoint).as_bytes(), Mode::Binary)
        .unwrap();
    let mut packet = encode(std::slice::from_ref(&signature), Encoding::Binary).unwrap();
    let at = packet.len() - from_end;
    packet[at] ^= 0x01;
    let mut read = ferrohealth_openpgp_pq::signature::read_all(&packet).unwrap();
    with_proof(checkpoint, &read.remove(0))
}

#[tokio::test]
async fn a_checkpoint_signed_by_a_composite_key_of_its_system_is_held() {
    let (key, signer) = composite();
    let witness = trusting(&[&key]);
    let body = signed_by(&signer, unsigned(SYSTEM, 7));
    let Deposited::Held(held) = witness.deposit(&cdr(), &body).await.unwrap() else {
        panic!("a checkpoint with a valid RFC 9980 proof is held");
    };
    assert_eq!(held.sequence(), 7);
}

#[tokio::test]
async fn any_certificate_of_the_systems_set_verifies_so_a_key_rolls_over() {
    let (old, _) = composite();
    let (new, signer) = composite();
    let witness = trusting(&[&old, &new]);
    let body = signed_by(&signer, unsigned(SYSTEM, 8));
    assert!(matches!(
        witness.deposit(&cdr(), &body).await.unwrap(),
        Deposited::Held(_)
    ));
}

#[tokio::test]
async fn a_classical_only_proof_is_refused() {
    let (key, _) = composite();
    let witness = trusting(&[&key]);
    let rng = rand::rngs::OsRng;
    let classical = SecretKeyParamsBuilder::default()
        .version(KeyVersion::V6)
        .key_type(KeyType::Ed25519)
        .can_certify(true)
        .can_sign(true)
        .primary_user_id("Example Hospital <cdr@example.org>".to_owned())
        .build()
        .unwrap()
        .generate(rng)
        .unwrap();
    let checkpoint = unsigned(SYSTEM, 9);
    let signature = DetachedSignature::sign_binary_data(
        rng,
        &classical.primary_key,
        &Password::empty(),
        HashAlgorithm::Sha512,
        signed_form(&checkpoint).as_bytes(),
    )
    .unwrap();
    let refusal = refusal(&witness, &with_proof(checkpoint, &signature)).await;
    assert!(
        matches!(
            refusal,
            Rfc9980Refusal::Unverified(OpenPgpError::Algorithm { .. })
        ),
        "{refusal:?}"
    );
}

#[tokio::test]
async fn a_composite_proof_with_a_broken_ed25519_component_is_refused() {
    let (key, signer) = composite();
    let witness = trusting(&[&key]);
    let body = broken(
        &signer,
        unsigned(SYSTEM, 10),
        ML_DSA_65_SIGNATURE + ED25519_SIGNATURE,
    );
    let refusal = refusal(&witness, &body).await;
    assert!(
        matches!(
            refusal,
            Rfc9980Refusal::Unverified(OpenPgpError::Invalid(_))
        ),
        "{refusal:?}"
    );
}

#[tokio::test]
async fn a_composite_proof_with_a_broken_ml_dsa_component_is_refused() {
    let (key, signer) = composite();
    let witness = trusting(&[&key]);
    let body = broken(&signer, unsigned(SYSTEM, 11), 1);
    let refusal = refusal(&witness, &body).await;
    assert!(
        matches!(
            refusal,
            Rfc9980Refusal::Unverified(OpenPgpError::Invalid(_))
        ),
        "{refusal:?}"
    );
}

#[tokio::test]
async fn a_checkpoint_changed_after_signing_is_refused() {
    let (key, signer) = composite();
    let witness = trusting(&[&key]);
    let body = signed_by(&signer, unsigned(SYSTEM, 12));
    let mut changed: AccessLogCheckpoint = serde_json::from_slice(&body).unwrap();
    changed.digest = "bb22".to_owned();
    let refusal = refusal(&witness, &serde_json::to_vec(&changed).unwrap()).await;
    assert!(
        matches!(
            refusal,
            Rfc9980Refusal::Unverified(OpenPgpError::Invalid(_))
        ),
        "{refusal:?}"
    );
}

#[tokio::test]
async fn a_proof_by_a_key_the_system_is_not_trusted_with_is_refused() {
    let (key, _) = composite();
    let (_, stranger) = composite();
    let witness = trusting(&[&key]);
    let refusal = refusal(&witness, &signed_by(&stranger, unsigned(SYSTEM, 13))).await;
    assert!(
        matches!(refusal, Rfc9980Refusal::Unverified(_)),
        "{refusal:?}"
    );
}

#[tokio::test]
async fn a_system_with_no_certificates_is_refused() {
    let (key, signer) = composite();
    let proofs = Rfc9980Proofs::new().trust(
        SystemId::new("other.example.org"),
        [key.certificate().clone()],
    );
    let witness = witness(Memory::default()).with_proof_check(Arc::new(proofs));
    let refusal = refusal(&witness, &signed_by(&signer, unsigned(SYSTEM, 14))).await;
    assert!(
        matches!(&refusal, Rfc9980Refusal::UnknownSystem(system) if system.as_str() == SYSTEM),
        "{refusal:?}"
    );
}
