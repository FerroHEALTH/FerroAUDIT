// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A [`ProofCheck`] that holds a checkpoint only when its `proof` is an
//! RFC 9980 ML-DSA-65+Ed25519 signature by a certificate its system is
//! trusted with (feature `proof-rfc9980`).
//!
//! The proof is one `OpenPGP` detached signature, ASCII-armored or binary, of
//! RFC 9580 version 6 by public-key algorithm 30, over the RFC 8785 canonical
//! form of the checkpoint without its `proof` member, which
//! `openehr-rm`'s `canonical_object_without` writes. Both component
//! signatures must verify (RFC 9980 §3.2), so a classical signature, a
//! signature of any other algorithm and a composite signature with one
//! broken component are each refused. `ferrohealth-openpgp-pq` verifies it,
//! over rPGP and aws-lc-rs; under this feature the rPGP types its
//! `Certificate` exposes are part of this crate's public API.
//!
//! No specification governs the signed form: our own design, bound to the
//! form FerroEHR signs, since the openEHR RM leaves `ATTESTATION.proof`
//! unspecified (FerroHEALTH/FerroEHR#6601).

use std::collections::BTreeMap;
use std::fmt;

use ferrohealth_openpgp_pq::certificate::Certificate;
use ferrohealth_openpgp_pq::error::Error as OpenPgpError;
use openehr_rm::draft::access_log::access_log::access_log_checkpoint::AccessLogCheckpoint;
use openehr_rm::v1_2::common::change_control::canonical_serializer_impl::canonical_object_without;

use super::{ProofCheck, ProofRefused, SystemId};

/// The checkpoint member that carries the proof and is left out of the
/// signed form.
const PROOF: &str = "proof";

/// The certificates each recording system's checkpoints are verified
/// against: a set per system, so a system can roll its key over while
/// checkpoints signed by the old one are still deposited.
#[derive(Clone, Default)]
pub struct Rfc9980Proofs {
    systems: BTreeMap<SystemId, Vec<Certificate>>,
}

impl Rfc9980Proofs {
    /// The check that trusts no system yet, and so refuses every proof.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// This check, with `certificates` added to the set `system` is trusted
    /// with.
    #[must_use]
    pub fn trust(
        mut self,
        system: SystemId,
        certificates: impl IntoIterator<Item = Certificate>,
    ) -> Self {
        self.systems.entry(system).or_default().extend(certificates);
        self
    }

    /// Verifies `checkpoint`'s proof against the certificates of its system.
    ///
    /// # Errors
    ///
    /// [`Rfc9980Refusal::UnknownSystem`] when no certificate is trusted for
    /// the checkpoint's system, [`Rfc9980Refusal::CanonicalForm`] when the
    /// checkpoint has no canonical form, [`Rfc9980Refusal::Unreadable`] and
    /// [`Rfc9980Refusal::NotOne`] when the proof is not one `OpenPGP`
    /// signature, and [`Rfc9980Refusal::Unverified`] when no certificate of
    /// the system verifies it as an RFC 9980 signature over that form.
    pub fn verify(&self, checkpoint: &AccessLogCheckpoint) -> Result<(), Rfc9980Refusal> {
        let system = SystemId::new(checkpoint.system_id.clone());
        let certificates = match self.systems.get(&system) {
            Some(certificates) if !certificates.is_empty() => certificates,
            _ => return Err(Rfc9980Refusal::UnknownSystem(system)),
        };
        let signed = canonical_object_without(checkpoint, &[PROOF])
            .map_err(Rfc9980Refusal::CanonicalForm)?;
        let mut signatures =
            ferrohealth_openpgp_pq::signature::read_all(checkpoint.proof.as_bytes())
                .map_err(Rfc9980Refusal::Unreadable)?;
        let found = signatures.len();
        let (Some(signature), None) = (signatures.pop(), signatures.pop()) else {
            return Err(Rfc9980Refusal::NotOne { found });
        };
        let mut refused: Option<OpenPgpError> = None;
        for certificate in certificates {
            match certificate.verify(&signature.signature, signed.as_bytes()) {
                Ok(_) => return Ok(()),
                // NOTE: RFC 9580 §5.2.3.35: a signature naming another key's fingerprint says
                // nothing about this signature's form, so any other reason is reported over it.
                Err(OpenPgpError::Issuer) if refused.is_some() => {}
                Err(error) => refused = Some(error),
            }
        }
        Err(Rfc9980Refusal::Unverified(
            refused.unwrap_or(OpenPgpError::Issuer),
        ))
    }
}

impl fmt::Debug for Rfc9980Proofs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut map = f.debug_map();
        for (system, certificates) in &self.systems {
            let fingerprints: Vec<String> = certificates
                .iter()
                .map(|certificate| certificate.fingerprint().to_string())
                .collect();
            map.entry(&system.as_str(), &fingerprints);
        }
        map.finish()
    }
}

#[async_trait::async_trait]
impl ProofCheck for Rfc9980Proofs {
    async fn check(
        &self,
        checkpoint: &AccessLogCheckpoint,
        _json: &str,
    ) -> Result<(), ProofRefused> {
        self.verify(checkpoint)
            .map_err(|refusal| ProofRefused(Box::new(refusal)))
    }
}

/// Why [`Rfc9980Proofs`] refused a checkpoint's proof.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Rfc9980Refusal {
    /// No certificate is trusted for the checkpoint's system.
    #[error("no certificate is trusted for the system {0}")]
    UnknownSystem(SystemId),
    /// The checkpoint has no RFC 8785 canonical form.
    #[error("the checkpoint has no canonical form")]
    CanonicalForm(#[source] serde_json::Error),
    /// The proof is not `OpenPGP` signature packets.
    #[error("the proof is not an OpenPGP signature")]
    Unreadable(#[source] OpenPgpError),
    /// The proof holds more than one signature.
    #[error("the proof holds {found} signatures; a checkpoint carries one")]
    NotOne {
        /// How many signatures it holds.
        found: usize,
    },
    /// No certificate of the system verifies the proof as an RFC 9980
    /// ML-DSA-65+Ed25519 signature over the checkpoint.
    #[error("no certificate of the system verifies the proof as an RFC 9980 signature")]
    Unverified(#[source] OpenPgpError),
}
