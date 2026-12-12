// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The HTTP surface of the witness: the deposit of one checkpoint and the
//! fetch of the held checkpoints of one system, answered as the product's
//! HTTP server writes them.
//!
//! The library links no HTTP server: the product mounts [`deposit`] on
//! `POST {base}/`[`PATH`] behind the authentication that names the
//! [`Depositor`] (IUA or mutual TLS), and [`fetch`] on `GET {base}/`[`PATH`]
//! behind the access it gives verifiers.
//!
//! A client, a depositor or a verifier, builds its request with
//! [`deposit_path`] and [`fetch_path`] and reads the answer with
//! [`read_deposit`] and [`read_page`] into the types the server writes:
//! [`HeldCheckpoint`], [`Page`] and [`Problem`].
//! A refusal is answered as RFC 9457 problem details, and a `503` carries
//! the store's expected wait as `Retry-After` (RFC 9110 §10.2.3) when the
//! store names one. No specification governs this surface: our own design.

use std::num::NonZeroUsize;
use std::time::Duration;

use http::{HeaderValue, StatusCode};
use jiff::Timestamp;
use openehr_rm::draft::access_log::access_log::access_log_checkpoint::AccessLogCheckpoint;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use super::{CheckpointStore, DepositError, Deposited, Depositor, Held, SystemId, Witness};

/// The path of the witness's resource below the product's base: the deposit
/// is a `POST` to it and the fetch a `GET` of it.
pub const PATH: &str = "access-log-checkpoints";

/// The deposit URL path below `base`, such as `/audit` or
/// `https://witness.example.org/audit`: `{base}/`[`PATH`].
#[must_use]
pub fn deposit_path(base: &str) -> String {
    format!("{}/{PATH}", base.trim_end_matches('/'))
}

/// The fetch URL path and query below `base` for the held checkpoints of
/// `system` from sequence `from` on, at most `count` of them, each value
/// percent-encoded.
#[must_use]
pub fn fetch_path(base: &str, system: &SystemId, from: i64, count: NonZeroUsize) -> String {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("system_id", system.as_str())
        .append_pair("from", &from.to_string())
        .append_pair("_count", &count.to_string())
        .finish();
    format!("{}?{query}", deposit_path(base))
}

/// The media type of a held checkpoint and of a page of them.
pub const JSON: &str = "application/json";

/// The media type of a refusal (RFC 9457 §3).
pub const PROBLEM: &str = "application/problem+json";

/// The page size [`fetch`] answers with when the query names none.
pub const DEFAULT_COUNT: NonZeroUsize = NonZeroUsize::MIN.saturating_add(99);

/// The largest page size [`fetch`] answers with.
pub const MAX_COUNT: usize = 1000;

/// What the product's server answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The HTTP status.
    pub status: StatusCode,
    /// The `Content-Type` of the body: [`JSON`] or [`PROBLEM`].
    pub content_type: &'static str,
    /// The body.
    pub body: Vec<u8>,
    /// The wait a `503` asks of its client, the store's
    /// [`StoreError::retry_after`](super::StoreError::retry_after); `None` on
    /// every other answer and when the store named no wait. The product's
    /// server writes it as the `Retry-After` field
    /// [`Answer::retry_after_value`] gives.
    pub retry_after: Option<Duration>,
}

impl Answer {
    /// The `Retry-After` field value of [`Answer::retry_after`]: its
    /// `delay-seconds`, whole seconds rounded up so the client never comes
    /// back early (RFC 9110 §10.2.3).
    #[must_use]
    pub fn retry_after_value(&self) -> Option<HeaderValue> {
        let wait = self.retry_after?;
        let seconds = wait
            .as_secs()
            .saturating_add(u64::from(wait.subsec_nanos() > 0));
        Some(HeaderValue::from(seconds))
    }
}

/// A held checkpoint on the wire: the answer of a `201` or `200` deposit, an
/// entry of a [`Page`], and the `held` member of a contradiction's
/// [`Problem`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeldCheckpoint {
    /// The system the checkpoint seals.
    pub system_id: String,
    /// The number of the last record it covers.
    pub sequence: i64,
    /// Whom the witness received it from.
    pub depositor: String,
    /// When the witness received it, by its own clock, in UTC.
    pub received: Timestamp,
    /// The checkpoint, the JSON exactly as the witness received it.
    pub checkpoint: Box<RawValue>,
}

impl HeldCheckpoint {
    /// The wire form of `held`.
    ///
    /// # Errors
    ///
    /// A [`serde_json::Error`] when the held JSON is not JSON, which a store
    /// that holds only what the witness gave it never causes.
    pub fn of(held: &Held) -> Result<Self, serde_json::Error> {
        Ok(Self {
            system_id: held.checkpoint().system_id.clone(),
            sequence: held.sequence(),
            depositor: held.depositor().as_str().to_owned(),
            received: held.received(),
            checkpoint: RawValue::from_string(held.json().to_owned())?,
        })
    }

    /// The checkpoint, read as an `ACCESS_LOG_CHECKPOINT`, for a verifier.
    ///
    /// # Errors
    ///
    /// A [`serde_json::Error`] when it is not one.
    pub fn read_checkpoint(&self) -> Result<AccessLogCheckpoint, serde_json::Error> {
        serde_json::from_str(self.checkpoint.get())
    }
}

impl PartialEq for HeldCheckpoint {
    fn eq(&self, other: &Self) -> bool {
        self.system_id == other.system_id
            && self.sequence == other.sequence
            && self.depositor == other.depositor
            && self.received == other.received
            && self.checkpoint.get() == other.checkpoint.get()
    }
}

/// A page of held checkpoints, the answer of a fetch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    /// The system the checkpoints seal.
    pub system_id: String,
    /// The held checkpoints, in sequence order.
    pub checkpoints: Vec<HeldCheckpoint>,
    /// The sequence the next page starts from, when this page is full.
    pub next: Option<i64>,
}

/// A refusal as RFC 9457 §3.1 problem details, with the held checkpoint of a
/// contradiction as the extension member `held` (§3.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    /// The problem type: `about:blank`, so the title is the status phrase
    /// (§4.2.1).
    #[serde(rename = "type")]
    pub kind: String,
    /// The status phrase.
    pub title: String,
    /// The HTTP status.
    pub status: u16,
    /// What was refused, and why.
    pub detail: String,
    /// The checkpoint held at the position a `409` deposit contradicts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<HeldCheckpoint>,
}

/// What a deposit came to, as a client reads the answer.
#[derive(Debug, Clone, PartialEq)]
pub enum DepositAnswer {
    /// `201`: the checkpoint is now held.
    Held(HeldCheckpoint),
    /// `200`: the same checkpoint was already held.
    AlreadyHeld(HeldCheckpoint),
}

/// Why a client's request to the witness did not succeed, as it reads the
/// answer.
#[derive(Debug, thiserror::Error)]
pub enum WitnessRefusal {
    /// `409`: another checkpoint is held at the deposit's position.
    #[error("the witness holds another checkpoint at that position: {}", .0.detail)]
    Contradiction(Box<Problem>),
    /// `400`, `403` or `422`: the witness refused the request.
    #[error("the witness refused the request ({}): {}", .0.status, .0.detail)]
    Refused(Box<Problem>),
    /// `503`: the witness's store cannot answer now; the client retries
    /// after the answer's `Retry-After`.
    #[error("the witness is unavailable: {}", .0.detail)]
    Unavailable(Box<Problem>),
    /// A status the witness never answers this request with.
    #[error("the witness answered the unexpected status {status}")]
    Unexpected {
        /// The status.
        status: StatusCode,
    },
    /// A body that does not read as the answer its status names.
    #[error("the witness's {status} answer does not read as its contract says")]
    Unreadable {
        /// The status.
        status: StatusCode,
        /// Why.
        #[source]
        source: serde_json::Error,
    },
}

/// Reads the answer to a deposit: its `status` and `body`.
///
/// # Errors
///
/// The [`WitnessRefusal`] the answer is.
pub fn read_deposit(status: StatusCode, body: &[u8]) -> Result<DepositAnswer, WitnessRefusal> {
    match status {
        StatusCode::CREATED => decode(status, body).map(DepositAnswer::Held),
        StatusCode::OK => decode(status, body).map(DepositAnswer::AlreadyHeld),
        _ => Err(refused(status, body)),
    }
}

/// Reads the answer to a fetch: its `status` and `body`.
///
/// # Errors
///
/// The [`WitnessRefusal`] the answer is.
pub fn read_page(status: StatusCode, body: &[u8]) -> Result<Page, WitnessRefusal> {
    if status == StatusCode::OK {
        decode(status, body)
    } else {
        Err(refused(status, body))
    }
}

fn decode<T: for<'de> Deserialize<'de>>(
    status: StatusCode,
    body: &[u8],
) -> Result<T, WitnessRefusal> {
    serde_json::from_slice(body).map_err(|source| WitnessRefusal::Unreadable { status, source })
}

fn refused(status: StatusCode, body: &[u8]) -> WitnessRefusal {
    let wrap: fn(Box<Problem>) -> WitnessRefusal = match status {
        StatusCode::CONFLICT => WitnessRefusal::Contradiction,
        StatusCode::BAD_REQUEST | StatusCode::FORBIDDEN | StatusCode::UNPROCESSABLE_ENTITY => {
            WitnessRefusal::Refused
        }
        StatusCode::SERVICE_UNAVAILABLE => WitnessRefusal::Unavailable,
        _ => return WitnessRefusal::Unexpected { status },
    };
    match decode::<Problem>(status, body) {
        Ok(problem) => wrap(Box::new(problem)),
        Err(unreadable) => unreadable,
    }
}

/// Answers the deposit of `body`, the JSON of one checkpoint `depositor`
/// sent.
///
/// `201` when it is now held, `200` when it was held already, each with
/// the held checkpoint; `409` for a contradiction, with the checkpoint held
/// at that position; `400` for a body that is not JSON, `422` for one that
/// is no valid checkpoint or whose proof the product refused, `403` for a
/// system the depositor may not deposit for, and `503` when the store cannot
/// answer, which the depositor retries.
pub async fn deposit<S: CheckpointStore>(
    witness: &Witness<S>,
    depositor: &Depositor,
    body: &[u8],
) -> Answer {
    match witness.deposit(depositor, body).await {
        Ok(Deposited::Held(held)) => held_answer(StatusCode::CREATED, &held),
        Ok(Deposited::AlreadyHeld(held)) => held_answer(StatusCode::OK, &held),
        Err(error) => refusal(&error),
    }
}

/// Answers the fetch whose query string is `query`.
///
/// The parameters are `system_id` (required),
/// `from` (the first sequence, 1 when absent) and `_count` (the page size,
/// [`DEFAULT_COUNT`] when absent, at most [`MAX_COUNT`]). `200` with the page
/// and the sequence the next page starts from when this one is full; `400`
/// for a query it cannot read; `503` when the store cannot answer.
pub async fn fetch<S: CheckpointStore>(witness: &Witness<S>, query: &str) -> Answer {
    let parsed = match Query::read(query) {
        Ok(parsed) => parsed,
        Err(detail) => return problem(StatusCode::BAD_REQUEST, "Bad Request", detail, None),
    };
    match witness
        .fetch(&parsed.system, parsed.from, parsed.count)
        .await
    {
        Ok(held) => page(&parsed, &held),
        Err(error) => unavailable(&error, error.to_string()),
    }
}

/// The parameters of a fetch.
#[derive(Debug)]
struct Query {
    system: SystemId,
    from: i64,
    count: NonZeroUsize,
}

impl Query {
    fn read(query: &str) -> Result<Self, String> {
        let mut system = None;
        let mut from = None;
        let mut count = None;
        for (name, value) in url::form_urlencoded::parse(query.as_bytes()) {
            let slot = match name.as_ref() {
                "system_id" => &mut system,
                "from" => &mut from,
                "_count" => &mut count,
                other => return Err(format!("the parameter {other:?} is not known")),
            };
            if slot.replace(value.into_owned()).is_some() {
                return Err(format!("the parameter {name:?} is repeated"));
            }
        }
        let system = system
            .filter(|id| !id.is_empty())
            .map(SystemId::new)
            .ok_or_else(|| "the parameter \"system_id\" is required".to_owned())?;
        let from = match from {
            None => 1,
            Some(text) => text
                .parse::<i64>()
                .map_err(|error| format!("\"from\" is not a whole number: {error}"))?,
        };
        let count = match count {
            None => DEFAULT_COUNT,
            Some(text) => text
                .parse::<usize>()
                .ok()
                .filter(|n| *n <= MAX_COUNT)
                .and_then(NonZeroUsize::new)
                .ok_or_else(|| format!("\"_count\" is not a number from 1 to {MAX_COUNT}"))?,
        };
        Ok(Self {
            system,
            from,
            count,
        })
    }
}

fn held_answer(status: StatusCode, held: &Held) -> Answer {
    match HeldCheckpoint::of(held).and_then(|view| serde_json::to_vec(&view)) {
        Ok(body) => Answer {
            status,
            content_type: JSON,
            body,
            retry_after: None,
        },
        Err(_) => unwritable(),
    }
}

fn page(query: &Query, held: &[Held]) -> Answer {
    let views: Result<Vec<_>, _> = held.iter().map(HeldCheckpoint::of).collect();
    let next = if held.len() == query.count.get() {
        held.last().and_then(|last| last.sequence().checked_add(1))
    } else {
        None
    };
    let written = views.and_then(|checkpoints| {
        serde_json::to_vec(&Page {
            system_id: query.system.as_str().to_owned(),
            checkpoints,
            next,
        })
    });
    match written {
        Ok(body) => Answer {
            status: StatusCode::OK,
            content_type: JSON,
            body,
            retry_after: None,
        },
        Err(_) => unwritable(),
    }
}

fn refusal(error: &DepositError) -> Answer {
    let detail = error.to_string();
    match error {
        DepositError::NotUtf8(_) => problem(StatusCode::BAD_REQUEST, "Bad Request", detail, None),
        DepositError::NotACheckpoint(parse) if parse.is_syntax() || parse.is_eof() => {
            problem(StatusCode::BAD_REQUEST, "Bad Request", detail, None)
        }
        DepositError::NotACheckpoint(_)
        | DepositError::Invalid(_)
        | DepositError::ProofRefused(_) => problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Unprocessable Content",
            detail,
            None,
        ),
        DepositError::NotPermitted { .. } => {
            problem(StatusCode::FORBIDDEN, "Forbidden", detail, None)
        }
        DepositError::Contradiction { held } => match HeldCheckpoint::of(held) {
            Ok(view) => problem(StatusCode::CONFLICT, "Conflict", detail, Some(view)),
            Err(_) => unwritable(),
        },
        DepositError::Store(store) => unavailable(store, detail),
    }
}

/// The `503` of a store that cannot answer, with the wait it names.
fn unavailable(store: &super::StoreError, detail: String) -> Answer {
    let mut answer = problem(
        StatusCode::SERVICE_UNAVAILABLE,
        "Service Unavailable",
        detail,
        None,
    );
    if answer.status == StatusCode::SERVICE_UNAVAILABLE {
        answer.retry_after = store.retry_after();
    }
    answer
}

fn problem(
    status: StatusCode,
    title: &'static str,
    detail: String,
    held: Option<HeldCheckpoint>,
) -> Answer {
    let written = serde_json::to_vec(&Problem {
        kind: "about:blank".to_owned(),
        title: title.to_owned(),
        status: status.as_u16(),
        detail,
        held,
    });
    match written {
        Ok(body) => Answer {
            status,
            content_type: PROBLEM,
            body,
            retry_after: None,
        },
        Err(_) => unwritable(),
    }
}

/// The answer when a held checkpoint cannot be written back, which a store
/// that holds only what the witness gave it never causes.
fn unwritable() -> Answer {
    Answer {
        status: StatusCode::INTERNAL_SERVER_ERROR,
        content_type: PROBLEM,
        body: br#"{"type":"about:blank","title":"Internal Server Error","status":500}"#.to_vec(),
        retry_after: None,
    }
}
