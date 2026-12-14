// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The access-log checkpoint witness: a deposit held with its depositor and
//! receipt time, the same checkpoint found already held, a contradiction
//! refused and recorded with its evidence, every other refusal recorded, and
//! the held checkpoints fetched in sequence order. Every system, digest and
//! proof is synthetic.

mod http;
#[cfg(feature = "proof-rfc9980")]
mod rfc9980;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex};

use ehds_logging::witness::{
    CheckpointStore, Clock, DepositError, Deposited, Depositor, Depositors, Held, Holding,
    ProofCheck, ProofRefused, Refusal, RefusalReason, StoreError, SystemId, Witness,
};
use jiff::Timestamp;
use openehr_rm::draft::access_log::access_log::access_log_checkpoint::AccessLogCheckpoint;
use serde_json::json;

/// An insert-only store in memory.
#[derive(Debug, Default)]
struct Memory {
    held: Mutex<BTreeMap<(String, i64), Held>>,
    refusals: Mutex<Vec<Refusal>>,
    down: bool,
    wait: Option<std::time::Duration>,
}

impl Memory {
    /// The failure of a store that is down, with its wait when it names one.
    fn failure(&self) -> StoreError {
        match self.wait {
            Some(wait) => StoreError::unavailable_for("down", wait),
            None => StoreError::new("down"),
        }
    }
}

#[async_trait::async_trait]
impl CheckpointStore for Memory {
    async fn hold(&self, held: &Held) -> Result<Holding, StoreError> {
        if self.down {
            return Err(self.failure());
        }
        let mut map = self.held.lock().unwrap();
        let key = (held.system_id().as_str().to_owned(), held.sequence());
        if let Some(existing) = map.get(&key) {
            return Ok(Holding::Occupied(Box::new(existing.clone())));
        }
        map.insert(key, held.clone());
        Ok(Holding::Held)
    }

    async fn range(
        &self,
        system: &SystemId,
        from: i64,
        limit: NonZeroUsize,
    ) -> Result<Vec<Held>, StoreError> {
        if self.down {
            return Err(self.failure());
        }
        let map = self.held.lock().unwrap();
        Ok(map
            .range((system.as_str().to_owned(), from)..)
            .take_while(|((id, _), _)| id == system.as_str())
            .take(limit.get())
            .map(|(_, held)| held.clone())
            .collect())
    }

    async fn refused(&self, refusal: &Refusal) -> Result<(), StoreError> {
        if self.down {
            return Err(self.failure());
        }
        self.refusals.lock().unwrap().push(refusal.clone());
        Ok(())
    }
}

/// Each depositor and the systems it may deposit for.
#[derive(Debug)]
struct Allowed(BTreeSet<(String, String)>);

impl Depositors for Allowed {
    fn may_deposit(&self, depositor: &Depositor, system: &SystemId) -> bool {
        self.0
            .contains(&(depositor.as_str().to_owned(), system.as_str().to_owned()))
    }
}

/// A clock that says the same instant every time.
#[derive(Debug)]
struct Fixed(Timestamp);

impl Clock for Fixed {
    fn now(&self) -> Timestamp {
        self.0
    }
}

/// A proof check that refuses every proof.
#[derive(Debug)]
struct RefuseAll;

#[async_trait::async_trait]
impl ProofCheck for RefuseAll {
    async fn check(&self, _: &AccessLogCheckpoint, _: &str) -> Result<(), ProofRefused> {
        Err(ProofRefused("not signed by a trusted key".into()))
    }
}

const SYSTEM: &str = "cdr.example.org";
const AT: &str = "2026-12-03T10:00:00Z";

fn cdr() -> Depositor {
    Depositor::new("client-cdr")
}

fn witness(store: Memory) -> Witness<Memory> {
    let allowed = Allowed(BTreeSet::from([(
        "client-cdr".to_owned(),
        SYSTEM.to_owned(),
    )]));
    Witness::new(store, Arc::new(allowed)).with_clock(Arc::new(Fixed(AT.parse().unwrap())))
}

/// The JSON of the checkpoint of `system` at `sequence` over `digest`, as
/// FerroEHR publishes it.
fn checkpoint(system: &str, sequence: i64, digest: &str) -> Vec<u8> {
    laid_out(system, sequence, digest, true)
}

/// The JSON of that checkpoint, indented when `pretty`, compact otherwise.
#[expect(
    clippy::disallowed_types,
    reason = "the test's fixtures and wire assertions are JSON"
)]
fn laid_out(system: &str, sequence: i64, digest: &str, pretty: bool) -> Vec<u8> {
    let value = json!({
        "_type": "ACCESS_LOG_CHECKPOINT", "system_id": system,
        "sequence": sequence, "digest": digest, "algorithm": "SHA-256",
        "time_sealed": { "_type": "DV_DATE_TIME", "value": "2026-12-03T09:59:30Z" },
        "signer": { "_type": "PARTY_IDENTIFIED", "name": "Example Hospital" },
        "proof": "-----BEGIN PGP SIGNATURE-----\nsynthetic\n-----END PGP SIGNATURE-----"
    });
    if pretty {
        serde_json::to_vec_pretty(&value).unwrap()
    } else {
        serde_json::to_vec(&value).unwrap()
    }
}

fn page() -> NonZeroUsize {
    NonZeroUsize::new(100).unwrap()
}

#[tokio::test]
async fn a_deposit_is_held_with_its_depositor_receipt_time_and_bytes() {
    let witness = witness(Memory::default());
    let body = checkpoint(SYSTEM, 7, "aa11");
    let Deposited::Held(held) = witness.deposit(&cdr(), &body).await.unwrap() else {
        panic!("a first deposit is held");
    };
    assert_eq!(held.sequence(), 7);
    assert_eq!(held.system_id(), SystemId::new(SYSTEM));
    assert_eq!(held.depositor(), &cdr());
    assert_eq!(held.received(), AT.parse::<Timestamp>().unwrap());
    assert_eq!(held.json().as_bytes(), body.as_slice());
    let fetched = witness
        .fetch(&SystemId::new(SYSTEM), 1, page())
        .await
        .unwrap();
    assert_eq!(fetched, vec![held]);
}

#[tokio::test]
async fn the_same_checkpoint_again_is_already_held_whatever_its_layout() {
    let witness = witness(Memory::default());
    witness
        .deposit(&cdr(), &checkpoint(SYSTEM, 7, "aa11"))
        .await
        .unwrap();
    let compact = laid_out(SYSTEM, 7, "aa11", false);
    assert_ne!(compact, checkpoint(SYSTEM, 7, "aa11"));
    let again = witness.deposit(&cdr(), &compact).await.unwrap();
    let Deposited::AlreadyHeld(held) = again else {
        panic!("the same checkpoint is already held");
    };
    assert_eq!(
        held.json().as_bytes(),
        checkpoint(SYSTEM, 7, "aa11").as_slice()
    );
    assert!(witness.store().refusals.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_different_checkpoint_at_a_held_position_is_refused_and_recorded() {
    let witness = witness(Memory::default());
    witness
        .deposit(&cdr(), &checkpoint(SYSTEM, 7, "aa11"))
        .await
        .unwrap();
    let rewritten = checkpoint(SYSTEM, 7, "bb22");
    let refused = witness.deposit(&cdr(), &rewritten).await.unwrap_err();
    let DepositError::Contradiction { held } = refused else {
        panic!("a different digest at a held sequence is a contradiction, got {refused:?}");
    };
    assert_eq!(held.checkpoint().digest, "aa11");
    let fetched = witness
        .fetch(&SystemId::new(SYSTEM), 7, page())
        .await
        .unwrap();
    assert_eq!(fetched.len(), 1);
    assert_eq!(
        fetched[0].checkpoint().digest,
        "aa11",
        "the held checkpoint stays"
    );
    let refusals = witness.store().refusals.lock().unwrap().clone();
    assert_eq!(refusals.len(), 1);
    assert_eq!(refusals[0].reason, RefusalReason::Contradiction);
    assert_eq!(refusals[0].sequence, Some(7));
    assert_eq!(refusals[0].system_id, Some(SystemId::new(SYSTEM)));
    assert_eq!(
        refusals[0].contradicting.as_deref().map(str::as_bytes),
        Some(rewritten.as_slice()),
        "the contradicting checkpoint is kept as received"
    );
}

#[tokio::test]
async fn a_gap_below_the_newest_held_sequence_is_filled() {
    let witness = witness(Memory::default());
    witness
        .deposit(&cdr(), &checkpoint(SYSTEM, 9, "cc33"))
        .await
        .unwrap();
    let filled = witness
        .deposit(&cdr(), &checkpoint(SYSTEM, 4, "dd44"))
        .await
        .unwrap();
    assert!(matches!(filled, Deposited::Held(_)));
    let sequences: Vec<i64> = witness
        .fetch(&SystemId::new(SYSTEM), 1, page())
        .await
        .unwrap()
        .iter()
        .map(Held::sequence)
        .collect();
    assert_eq!(sequences, vec![4, 9]);
}

#[tokio::test]
async fn a_depositor_outside_the_allow_list_is_refused_and_recorded() {
    let witness = witness(Memory::default());
    let other = witness
        .deposit(
            &Depositor::new("client-other"),
            &checkpoint(SYSTEM, 1, "aa11"),
        )
        .await
        .unwrap_err();
    assert!(matches!(other, DepositError::NotPermitted { .. }));
    let foreign = witness
        .deposit(&cdr(), &checkpoint("other.example.org", 1, "aa11"))
        .await
        .unwrap_err();
    assert!(matches!(foreign, DepositError::NotPermitted { .. }));
    let reasons: Vec<_> = witness
        .store()
        .refusals
        .lock()
        .unwrap()
        .iter()
        .map(|r| (r.depositor.as_str().to_owned(), r.reason))
        .collect();
    assert_eq!(
        reasons,
        vec![
            ("client-other".to_owned(), RefusalReason::NotPermitted),
            ("client-cdr".to_owned(), RefusalReason::NotPermitted),
        ]
    );
    assert_eq!(
        witness
            .fetch(&SystemId::new("other.example.org"), 1, page())
            .await
            .unwrap(),
        Vec::<Held>::new()
    );
}

#[tokio::test]
async fn what_is_not_a_valid_checkpoint_is_refused_and_recorded() {
    let witness = witness(Memory::default());
    let not_json = witness.deposit(&cdr(), b"{not json").await.unwrap_err();
    assert!(matches!(not_json, DepositError::NotACheckpoint(_)));
    let not_utf8 = witness.deposit(&cdr(), &[0xff, 0xfe]).await.unwrap_err();
    assert!(matches!(not_utf8, DepositError::NotUtf8(_)));
    let zero = witness
        .deposit(&cdr(), &checkpoint(SYSTEM, 0, "aa11"))
        .await
        .unwrap_err();
    assert!(matches!(zero, DepositError::Invalid(_)));
    let reasons: Vec<_> = witness
        .store()
        .refusals
        .lock()
        .unwrap()
        .iter()
        .map(|r| (r.reason, r.sequence))
        .collect();
    assert_eq!(
        reasons,
        vec![
            (RefusalReason::NotACheckpoint, None),
            (RefusalReason::NotACheckpoint, None),
            (RefusalReason::Invalid, Some(0)),
        ]
    );
}

#[tokio::test]
async fn a_product_proof_check_refuses_before_anything_is_held() {
    let witness = witness(Memory::default()).with_proof_check(Arc::new(RefuseAll));
    let refused = witness
        .deposit(&cdr(), &checkpoint(SYSTEM, 3, "aa11"))
        .await
        .unwrap_err();
    assert!(matches!(refused, DepositError::ProofRefused(_)));
    assert_eq!(
        witness
            .fetch(&SystemId::new(SYSTEM), 1, page())
            .await
            .unwrap(),
        Vec::<Held>::new()
    );
    let reasons: Vec<_> = witness
        .store()
        .refusals
        .lock()
        .unwrap()
        .iter()
        .map(|r| r.reason)
        .collect();
    assert_eq!(reasons, vec![RefusalReason::ProofRefused]);
}

#[tokio::test]
async fn a_store_that_cannot_answer_fails_the_deposit_loudly() {
    let witness = witness(Memory {
        down: true,
        ..Memory::default()
    });
    let held = witness
        .deposit(&cdr(), &checkpoint(SYSTEM, 1, "aa11"))
        .await
        .unwrap_err();
    assert!(matches!(held, DepositError::Store(_)));
    let refusal = witness.deposit(&cdr(), b"{").await.unwrap_err();
    assert!(
        matches!(refusal, DepositError::Store(_)),
        "a refusal that cannot be recorded is a store failure"
    );
}

#[tokio::test]
async fn fetch_pages_one_system_in_sequence_order() {
    let witness = witness(Memory::default());
    for sequence in [5, 1, 3, 2, 4] {
        witness
            .deposit(&cdr(), &checkpoint(SYSTEM, sequence, "ee55"))
            .await
            .unwrap();
    }
    let sequences = |held: Vec<Held>| held.iter().map(Held::sequence).collect::<Vec<_>>();
    let system = SystemId::new(SYSTEM);
    let first = witness
        .fetch(&system, 1, NonZeroUsize::new(2).unwrap())
        .await
        .unwrap();
    assert_eq!(sequences(first), vec![1, 2]);
    let rest = witness.fetch(&system, 3, page()).await.unwrap();
    assert_eq!(sequences(rest), vec![3, 4, 5]);
}

#[test]
fn a_held_checkpoint_reads_back_from_its_stored_json() {
    let body = String::from_utf8(checkpoint(SYSTEM, 11, "ff66")).unwrap();
    let held = Held::from_store(body.clone(), cdr(), AT.parse().unwrap()).unwrap();
    assert_eq!(held.sequence(), 11);
    assert_eq!(held.json(), body);
    assert!(Held::from_store("{}".to_owned(), cdr(), AT.parse().unwrap()).is_err());
}

#[test]
fn every_refusal_reason_has_a_stable_code() {
    let codes: Vec<_> = [
        RefusalReason::NotACheckpoint,
        RefusalReason::Invalid,
        RefusalReason::NotPermitted,
        RefusalReason::ProofRefused,
        RefusalReason::Contradiction,
    ]
    .iter()
    .map(|r| r.code())
    .collect();
    assert_eq!(
        codes,
        vec![
            "not-a-checkpoint",
            "invalid",
            "not-permitted",
            "proof-refused",
            "contradiction"
        ]
    );
}
