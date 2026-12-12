// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A witness of an EHR system's access-log checkpoints, held outside the
//! system that writes the log (feature `witness`).
//!
//! An access log sealed in signed checkpoints shows a rewrite of the records
//! a checkpoint covers, and a removal of the newest records together with
//! their checkpoints shows only against a checkpoint kept where the writer of
//! the log cannot alter it. The witness is that place: a recording system
//! deposits each checkpoint it publishes, the witness holds it append-only
//! with the time it received it, refuses a different checkpoint at a
//! position it already holds, and hands the held checkpoints to a verifier.
//! Regulation (EU) 2016/679 Art 32(1)(b) asks for the ongoing integrity of
//! the systems that process personal data; Regulation (EU) 2025/327 names no
//! integrity measure for the log (Annex II 3.2 to 3.4), and no specification
//! governs a checkpoint witness: its whole design is our own.
//!
//! The checkpoint is FerroEHR's draft `ACCESS_LOG_CHECKPOINT`, consumed as
//! `openehr-rm` generates it.
//!
//! # What a held checkpoint asserts
//!
//! - **The witness received it from an authenticated depositor at a time.**
//!   The depositor is whom the product's server authenticated, and the time
//!   is the witness's own clock in UTC: the evidence of time is only as good
//!   as the deployment's clock synchronisation.
//! - **It is not a verified signature.** The witness does not check the
//!   checkpoint's `proof`; a verifier does, as it checks the seal against the
//!   records. A product that wants a proof checked before a deposit is held
//!   gives the witness a [`ProofCheck`], such as the RFC 9980 check of
//!   `rfc9980` (feature `proof-rfc9980`).
//! - **No other checkpoint is held at its position.** A deposit at a
//!   `(system_id, sequence)` the witness holds is the same checkpoint or a
//!   contradiction, which is refused and recorded with the contradicting
//!   checkpoint as received.
//!
//! The product supplies the store ([`CheckpointStore`], insert-only), who
//! may deposit for which system ([`Depositors`]) and the clock; the library
//! links no HTTP server and no store. [`http`] answers the deposit and the
//! fetch as the product's server writes them.

pub mod http;
#[cfg(feature = "proof-rfc9980")]
pub mod rfc9980;

use std::fmt;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use openehr_rm::draft::access_log::access_log::access_log_checkpoint::AccessLogCheckpoint;
use openehr_rm::draft::access_log::invariants::check_checkpoint;
use openehr_rm::draft::invariants::Violations;

/// The party the product's server authenticated as the sender of a deposit,
/// by the identity its authentication names, such as an OAuth 2.0 client id
/// or the subject of a client certificate.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Depositor(String);

impl Depositor {
    /// The depositor named `identity`.
    #[must_use]
    pub fn new(identity: impl Into<String>) -> Self {
        Self(identity.into())
    }

    /// The identity.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Depositor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The recording system whose log a checkpoint seals, by the checkpoint's
/// `system_id`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SystemId(String);

impl SystemId {
    /// The system named `id`.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The id.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SystemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A checkpoint the witness holds: the checkpoint, the JSON it arrived as,
/// whom it came from and when the witness received it.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    checkpoint: AccessLogCheckpoint,
    json: String,
    depositor: Depositor,
    received: Timestamp,
}

impl Held {
    /// The held checkpoint as a store reads it back.
    ///
    /// # Errors
    ///
    /// [`DepositError::NotACheckpoint`] or [`DepositError::Invalid`] when
    /// `json` is not an `ACCESS_LOG_CHECKPOINT`, which a store that holds
    /// only what the witness gave it never returns.
    pub fn from_store(
        json: String,
        depositor: Depositor,
        received: Timestamp,
    ) -> Result<Self, DepositError> {
        let checkpoint = parse(&json)?;
        Ok(Self {
            checkpoint,
            json,
            depositor,
            received,
        })
    }

    /// The checkpoint.
    #[must_use]
    pub fn checkpoint(&self) -> &AccessLogCheckpoint {
        &self.checkpoint
    }

    /// The system the checkpoint seals.
    #[must_use]
    pub fn system_id(&self) -> SystemId {
        SystemId::new(self.checkpoint.system_id.clone())
    }

    /// The number of the last record the checkpoint covers.
    #[must_use]
    pub fn sequence(&self) -> i64 {
        self.checkpoint.sequence
    }

    /// The JSON the checkpoint arrived as, byte for byte, which a verifier
    /// reads.
    #[must_use]
    pub fn json(&self) -> &str {
        &self.json
    }

    /// Whom the witness received it from.
    #[must_use]
    pub fn depositor(&self) -> &Depositor {
        &self.depositor
    }

    /// When the witness received it, by its own clock, in UTC.
    #[must_use]
    pub fn received(&self) -> Timestamp {
        self.received
    }
}

/// What a store answers to [`CheckpointStore::hold`].
#[derive(Debug, Clone, PartialEq)]
pub enum Holding {
    /// The checkpoint is now held.
    Held,
    /// The position was already taken, by this checkpoint.
    Occupied(Box<Held>),
}

/// A deposit the witness refused, which the store records.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    /// Whom the deposit came from.
    pub depositor: Depositor,
    /// When the witness received it.
    pub received: Timestamp,
    /// The system the deposit named, when it read as a checkpoint.
    pub system_id: Option<SystemId>,
    /// The sequence the deposit named, when it read as a checkpoint.
    pub sequence: Option<i64>,
    /// Why it was refused.
    pub reason: RefusalReason,
    /// The deposit as received, kept when it contradicts a held checkpoint:
    /// it is the evidence of the contradiction.
    pub contradicting: Option<String>,
}

/// Why the witness refused a deposit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    /// It is not an `ACCESS_LOG_CHECKPOINT` in its JSON form.
    NotACheckpoint,
    /// It breaks an invariant of `ACCESS_LOG_CHECKPOINT`.
    Invalid,
    /// The depositor may not deposit for the system it names.
    NotPermitted,
    /// The product's [`ProofCheck`] refused its proof.
    ProofRefused,
    /// Another checkpoint is held at its position.
    Contradiction,
}

impl RefusalReason {
    /// A stable name for the reason, for a store's column.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::NotACheckpoint => "not-a-checkpoint",
            Self::Invalid => "invalid",
            Self::NotPermitted => "not-permitted",
            Self::ProofRefused => "proof-refused",
            Self::Contradiction => "contradiction",
        }
    }
}

/// The product's append-only store of held checkpoints and of refusals.
///
/// It has no method that replaces or removes a held checkpoint, and its
/// implementation offers none to the witness.
#[async_trait::async_trait]
pub trait CheckpointStore: Send + Sync {
    /// Holds `held` at its `(system_id, sequence)` unless that position is
    /// taken, atomically: a position taken by a concurrent deposit answers
    /// [`Holding::Occupied`] with what it holds.
    ///
    /// # Errors
    ///
    /// A [`StoreError`] when the store cannot answer.
    async fn hold(&self, held: &Held) -> Result<Holding, StoreError>;

    /// The held checkpoints of `system` from sequence `from` on, in sequence
    /// order, at most `limit`.
    ///
    /// # Errors
    ///
    /// A [`StoreError`] when the store cannot answer.
    async fn range(
        &self,
        system: &SystemId,
        from: i64,
        limit: NonZeroUsize,
    ) -> Result<Vec<Held>, StoreError>;

    /// Records a refused deposit.
    ///
    /// # Errors
    ///
    /// A [`StoreError`] when the refusal cannot be recorded.
    async fn refused(&self, refusal: &Refusal) -> Result<(), StoreError>;
}

/// Why a store could not answer, and how long it expects to stay so when it
/// knows.
#[derive(Debug, thiserror::Error)]
#[error("the checkpoint store could not answer")]
pub struct StoreError {
    #[source]
    source: Box<dyn std::error::Error + Send + Sync>,
    retry_after: Option<Duration>,
}

impl StoreError {
    /// The store could not answer because of `source`, for a time it does
    /// not know.
    #[must_use]
    pub fn new(source: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Self {
        Self {
            source: source.into(),
            retry_after: None,
        }
    }

    /// The store could not answer because of `source`, and expects to stay
    /// unavailable for `wait`.
    #[must_use]
    pub fn unavailable_for(
        source: impl Into<Box<dyn std::error::Error + Send + Sync>>,
        wait: Duration,
    ) -> Self {
        Self {
            source: source.into(),
            retry_after: Some(wait),
        }
    }

    /// How long the store expects to stay unavailable, when it knows:
    /// [`http`] writes it as `Retry-After` on its `503` (RFC 9110 §10.2.3).
    /// `None` sends no field, since a guessed wait would mislead the
    /// depositor.
    #[must_use]
    pub fn retry_after(&self) -> Option<Duration> {
        self.retry_after
    }
}

/// Who may deposit checkpoints for which system, as the product decides.
pub trait Depositors: Send + Sync + fmt::Debug {
    /// Whether `depositor` may deposit checkpoints of `system`.
    fn may_deposit(&self, depositor: &Depositor, system: &SystemId) -> bool;
}

/// A product's check of a checkpoint's proof before it is held; the witness
/// checks none of its own.
#[async_trait::async_trait]
pub trait ProofCheck: Send + Sync + fmt::Debug {
    /// Checks the proof of `checkpoint`, which arrived as `json`.
    ///
    /// # Errors
    ///
    /// A [`ProofRefused`] when the proof does not hold.
    async fn check(&self, checkpoint: &AccessLogCheckpoint, json: &str)
    -> Result<(), ProofRefused>;
}

/// Why a [`ProofCheck`] refused a proof.
#[derive(Debug, thiserror::Error)]
#[error("the checkpoint's proof was refused")]
pub struct ProofRefused(#[source] pub Box<dyn std::error::Error + Send + Sync>);

/// The witness's clock.
pub trait Clock: Send + Sync + fmt::Debug {
    /// Now, in UTC.
    fn now(&self) -> Timestamp;
}

/// The system clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }
}

/// What a deposit came to.
#[derive(Debug, Clone, PartialEq)]
pub enum Deposited {
    /// The checkpoint is now held.
    Held(Held),
    /// The same checkpoint was already held, as this.
    AlreadyHeld(Held),
}

/// Why a deposit was not held.
#[derive(Debug, thiserror::Error)]
pub enum DepositError {
    /// The deposit is not UTF-8, which JSON is (RFC 8259 §8.1).
    #[error("the deposit is not UTF-8")]
    NotUtf8(#[source] std::str::Utf8Error),
    /// The deposit is not an `ACCESS_LOG_CHECKPOINT` in its JSON form.
    #[error("the deposit is not an ACCESS_LOG_CHECKPOINT")]
    NotACheckpoint(#[source] serde_json::Error),
    /// The deposit breaks an invariant of `ACCESS_LOG_CHECKPOINT`.
    #[error("the checkpoint breaks its invariants")]
    Invalid(#[source] Violations),
    /// The depositor may not deposit for the system the checkpoint names.
    #[error("{depositor} may not deposit checkpoints of {system}")]
    NotPermitted {
        /// The depositor.
        depositor: Depositor,
        /// The system.
        system: SystemId,
    },
    /// The product's [`ProofCheck`] refused the proof.
    #[error("the checkpoint's proof was refused")]
    ProofRefused(#[source] ProofRefused),
    /// Another checkpoint is held at the deposit's position; the held one
    /// stays.
    #[error("another checkpoint of {} is held at sequence {}", .held.checkpoint.system_id, .held.checkpoint.sequence)]
    Contradiction {
        /// The checkpoint held there.
        held: Box<Held>,
    },
    /// The store could not answer, or could not record the refusal.
    #[error("the checkpoint store could not answer")]
    Store(#[source] StoreError),
}

/// The witness over a product's store, its depositors and its clock.
#[derive(Debug, Clone)]
pub struct Witness<S> {
    store: S,
    depositors: Arc<dyn Depositors>,
    proof: Option<Arc<dyn ProofCheck>>,
    clock: Arc<dyn Clock>,
}

impl<S: CheckpointStore> Witness<S> {
    /// The witness over `store` that admits deposits as `depositors` decide,
    /// on the system clock, checking no proof.
    #[must_use]
    pub fn new(store: S, depositors: Arc<dyn Depositors>) -> Self {
        Self {
            store,
            depositors,
            proof: None,
            clock: Arc::new(SystemClock),
        }
    }

    /// The witness that has `check` judge each proof before a deposit is
    /// held.
    #[must_use]
    pub fn with_proof_check(mut self, check: Arc<dyn ProofCheck>) -> Self {
        self.proof = Some(check);
        self
    }

    /// The witness on `clock`.
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// The store.
    #[must_use]
    pub fn store(&self) -> &S {
        &self.store
    }

    /// Takes `body`, the JSON of one checkpoint `depositor` sent, and holds
    /// it, or finds it already held. Every refusal is recorded in the store
    /// before it is answered.
    ///
    /// # Errors
    ///
    /// The [`DepositError`] that refused the deposit, or
    /// [`DepositError::Store`] when the store cannot hold it or cannot record
    /// its refusal.
    pub async fn deposit(
        &self,
        depositor: &Depositor,
        body: &[u8],
    ) -> Result<Deposited, DepositError> {
        let received = self.clock.now();
        let refusal = |reason, checkpoint: Option<&AccessLogCheckpoint>| Refusal {
            depositor: depositor.clone(),
            received,
            system_id: checkpoint.map(|c| SystemId::new(c.system_id.clone())),
            sequence: checkpoint.map(|c| c.sequence),
            reason,
            contradicting: None,
        };
        let json = match std::str::from_utf8(body) {
            Ok(json) => json,
            Err(error) => {
                self.refuse(&refusal(RefusalReason::NotACheckpoint, None))
                    .await?;
                return Err(DepositError::NotUtf8(error));
            }
        };
        let checkpoint: AccessLogCheckpoint = match serde_json::from_str(json) {
            Ok(checkpoint) => checkpoint,
            Err(error) => {
                self.refuse(&refusal(RefusalReason::NotACheckpoint, None))
                    .await?;
                return Err(DepositError::NotACheckpoint(error));
            }
        };
        if let Err(violations) = check_checkpoint(&checkpoint) {
            self.refuse(&refusal(RefusalReason::Invalid, Some(&checkpoint)))
                .await?;
            return Err(DepositError::Invalid(violations));
        }
        let system = SystemId::new(checkpoint.system_id.clone());
        if !self.depositors.may_deposit(depositor, &system) {
            self.refuse(&refusal(RefusalReason::NotPermitted, Some(&checkpoint)))
                .await?;
            return Err(DepositError::NotPermitted {
                depositor: depositor.clone(),
                system,
            });
        }
        if let Some(proof) = &self.proof
            && let Err(refused) = proof.check(&checkpoint, json).await
        {
            self.refuse(&refusal(RefusalReason::ProofRefused, Some(&checkpoint)))
                .await?;
            return Err(DepositError::ProofRefused(refused));
        }
        let held = Held {
            checkpoint,
            json: json.to_owned(),
            depositor: depositor.clone(),
            received,
        };
        match self.store.hold(&held).await.map_err(DepositError::Store)? {
            Holding::Held => Ok(Deposited::Held(held)),
            Holding::Occupied(existing) if existing.checkpoint == held.checkpoint => {
                Ok(Deposited::AlreadyHeld(*existing))
            }
            Holding::Occupied(existing) => {
                let mut contradiction =
                    refusal(RefusalReason::Contradiction, Some(&held.checkpoint));
                contradiction.contradicting = Some(held.json);
                self.refuse(&contradiction).await?;
                Err(DepositError::Contradiction { held: existing })
            }
        }
    }

    /// The held checkpoints of `system` from sequence `from` on, in sequence
    /// order, at most `limit`, for a verifier.
    ///
    /// # Errors
    ///
    /// A [`StoreError`] when the store cannot answer.
    pub async fn fetch(
        &self,
        system: &SystemId,
        from: i64,
        limit: NonZeroUsize,
    ) -> Result<Vec<Held>, StoreError> {
        self.store.range(system, from, limit).await
    }

    async fn refuse(&self, refusal: &Refusal) -> Result<(), DepositError> {
        self.store
            .refused(refusal)
            .await
            .map_err(DepositError::Store)
    }
}

/// `json` read as a checkpoint that keeps its invariants.
fn parse(json: &str) -> Result<AccessLogCheckpoint, DepositError> {
    let checkpoint: AccessLogCheckpoint =
        serde_json::from_str(json).map_err(DepositError::NotACheckpoint)?;
    check_checkpoint(&checkpoint).map_err(DepositError::Invalid)?;
    Ok(checkpoint)
}
