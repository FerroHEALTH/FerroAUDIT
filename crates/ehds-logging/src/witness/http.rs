// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: BUSL-1.1

//! The HTTP surface of the witness: the deposit of one checkpoint and the
//! fetch of the held checkpoints of one system, answered as the product's
//! HTTP server writes them.
//!
//! The library links no HTTP server: the product mounts [`deposit`] on
//! `POST {base}/access-log-checkpoints` behind the authentication that names
//! the [`Depositor`] (IUA or mutual TLS), and [`fetch`] on
//! `GET {base}/access-log-checkpoints` behind the access it gives verifiers.
//! A refusal is answered as RFC 9457 problem details, and a `503` carries
//! the store's expected wait as `Retry-After` (RFC 9110 §10.2.3) when the
//! store names one. No specification governs this surface: our own design.

use std::num::NonZeroUsize;
use std::time::Duration;

use http::{HeaderValue, StatusCode};
use serde::Serialize;
use serde_json::value::RawValue;

use super::{CheckpointStore, DepositError, Deposited, Depositor, Held, SystemId, Witness};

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

/// A held checkpoint as the surface writes it.
#[derive(Serialize)]
struct HeldView<'a> {
    system_id: &'a str,
    sequence: i64,
    depositor: &'a str,
    received: String,
    checkpoint: &'a RawValue,
}

/// A page of held checkpoints.
#[derive(Serialize)]
struct Page<'a> {
    system_id: &'a str,
    checkpoints: Vec<HeldView<'a>>,
    next: Option<i64>,
}

/// A refusal (RFC 9457 §3.1), with the held checkpoint of a contradiction.
#[derive(Serialize)]
struct Problem<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    title: &'static str,
    status: u16,
    detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    held: Option<HeldView<'a>>,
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

fn view(held: &Held) -> Result<HeldView<'_>, serde_json::Error> {
    Ok(HeldView {
        system_id: &held.checkpoint().system_id,
        sequence: held.sequence(),
        depositor: held.depositor().as_str(),
        received: held.received().to_string(),
        checkpoint: raw(held.json())?,
    })
}

fn raw(json: &str) -> Result<&RawValue, serde_json::Error> {
    serde_json::from_str(json)
}

fn held_answer(status: StatusCode, held: &Held) -> Answer {
    match view(held).and_then(|view| serde_json::to_vec(&view)) {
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
    let views: Result<Vec<_>, _> = held.iter().map(view).collect();
    let next = if held.len() == query.count.get() {
        held.last().and_then(|last| last.sequence().checked_add(1))
    } else {
        None
    };
    let written = views.and_then(|checkpoints| {
        serde_json::to_vec(&Page {
            system_id: query.system.as_str(),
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
        DepositError::Contradiction { held } => match view(held) {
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
    held: Option<HeldView<'_>>,
) -> Answer {
    let written = serde_json::to_vec(&Problem {
        kind: "about:blank",
        title,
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
