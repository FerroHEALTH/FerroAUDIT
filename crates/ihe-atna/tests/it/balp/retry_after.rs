// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A FHIR Feed repository that answers `503` (RFC 9110 §15.6.4) or `429`
//! (RFC 6585 §4) with `Retry-After` (RFC 9110 §10.2.3) names the wait before
//! the next attempt: the forwarder waits that long, at most the
//! repository's `between_rounds`, falls back to its own backoff when the
//! field names no wait or the status gives it no meaning, and keeps every
//! record spooled while it waits.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ferrohealth_smart::config::endpoint::EndpointSection;
use ihe_atna::atna::feed::{FeedError, FeedRepository};
use ihe_atna::atna::forwarder::Forwarder;
use ihe_atna::atna::spool::{Bounds, Spool};
use secrecy::ExposeSecret as _;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::feed::record;
use super::outbound::{cleartext, retry, table};
use crate::atna::until;
use crate::timing;

const BOUNDS: Bounds = Bounds {
    max_messages: 16,
    max_bytes: 64 << 20,
    write_timeout: Duration::from_secs(10),
};

/// The repository at `server`, one try a round, waiting `between_rounds`
/// after a failed round.
fn repository(server: &MockServer, between_rounds: &str) -> FeedRepository {
    let section = EndpointSection {
        timeout: "2s".parse().expect("a duration"),
        retry: retry(1, between_rounds, between_rounds),
        ..table(server)
    };
    cleartext(&section).expect("a repository")
}

/// A repository that answers its first request `status` with the
/// `Retry-After` value `asked`, when one is given, and `201` after that,
/// noting when each request arrived.
async fn answering_after(
    server: &MockServer,
    status: u16,
    asked: Option<String>,
) -> Arc<Mutex<Vec<Instant>>> {
    let arrivals = Arc::new(Mutex::new(Vec::new()));
    let noted = Arc::clone(&arrivals);
    Mock::given(method("POST"))
        .and(path("/arr/AuditEvent"))
        .respond_with(move |_: &wiremock::Request| {
            let mut arrivals = noted.lock().expect("the arrivals");
            arrivals.push(Instant::now());
            if arrivals.len() > 1 {
                return ResponseTemplate::new(201);
            }
            match &asked {
                Some(asked) => {
                    ResponseTemplate::new(status).insert_header("retry-after", asked.as_str())
                }
                None => ResponseTemplate::new(status),
            }
        })
        .mount(server)
        .await;
    arrivals
}

/// The time between the first two requests, once the record is delivered
/// within `within`.
async fn delivered_after(
    feed: FeedRepository,
    arrivals: &Mutex<Vec<Instant>>,
    within: Duration,
) -> Duration {
    let forwarder = Forwarder::fhir_feed(Spool::in_memory(BOUNDS), feed);
    let sent = record("Qz7-retry-after");
    forwarder
        .submit(secrecy::SecretSlice::from(sent.expose_secret().to_vec()))
        .await
        .expect("stored");
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let status = until(&forwarder, timing::deadline(within), |status| {
        status.delivered == 1
    })
    .await;
    running.abort();
    assert_eq!(1, status.delivered, "delivered after the asked wait");
    assert_eq!(1, status.retries, "one failed attempt");
    assert_eq!(0, status.depth.messages);
    let arrivals = arrivals.lock().expect("the arrivals");
    let [first, second] = arrivals.as_slice() else {
        panic!("two requests, got {}", arrivals.len());
    };
    second.duration_since(*first)
}

/// RFC 9110 §10.2.3: `delay-seconds` on a `503` is the wait, waited in
/// full and in place of a longer own backoff, which would be 15 s or more.
#[tokio::test]
async fn a_503_waits_the_seconds_its_retry_after_names() {
    let server = MockServer::start().await;
    let arrivals = answering_after(&server, 503, Some("1".to_owned())).await;
    let waited = delivered_after(
        repository(&server, "30s"),
        &arrivals,
        Duration::from_secs(3),
    )
    .await;
    assert!(waited >= Duration::from_secs(1), "never sooner: {waited:?}");
    assert!(
        waited < Duration::from_secs(10),
        "the asked wait: {waited:?}"
    );
}

/// RFC 6585 §4: a `429` may say how long to wait with `Retry-After`.
#[tokio::test]
async fn a_429_waits_the_seconds_its_retry_after_names() {
    let server = MockServer::start().await;
    let arrivals = answering_after(&server, 429, Some("1".to_owned())).await;
    let waited = delivered_after(
        repository(&server, "30s"),
        &arrivals,
        Duration::from_secs(3),
    )
    .await;
    assert!(waited >= Duration::from_secs(1), "never sooner: {waited:?}");
    assert!(
        waited < Duration::from_secs(10),
        "the asked wait: {waited:?}"
    );
}

/// RFC 9110 §5.6.7: an HTTP-date names the instant to wait for.
#[tokio::test]
async fn an_http_date_waits_until_the_instant_it_names() {
    let server = MockServer::start().await;
    let at = jiff::Timestamp::now()
        .checked_add(jiff::SignedDuration::from_secs(3))
        .expect("an instant");
    let date = jiff::fmt::rfc2822::DateTimePrinter::new()
        .timestamp_to_rfc9110_string(&at)
        .expect("an HTTP-date");
    let arrivals = answering_after(&server, 503, Some(date)).await;
    let waited = delivered_after(
        repository(&server, "30s"),
        &arrivals,
        Duration::from_secs(5),
    )
    .await;
    // The date names whole seconds, so it may fall up to one second short.
    assert!(waited >= Duration::from_secs(2), "never sooner: {waited:?}");
    assert!(
        waited < Duration::from_secs(10),
        "the asked wait: {waited:?}"
    );
}

/// A wait longer than `between_rounds` is held to it, so a repository
/// cannot stall the audit trail past the operator's bound.
#[tokio::test]
async fn a_retry_after_past_between_rounds_is_held_to_it() {
    let server = MockServer::start().await;
    let arrivals = answering_after(&server, 503, Some("3600".to_owned())).await;
    let waited =
        delivered_after(repository(&server, "1s"), &arrivals, Duration::from_secs(3)).await;
    assert!(
        waited >= Duration::from_secs(1),
        "between_rounds, unjittered: {waited:?}"
    );
    assert!(waited < Duration::from_secs(5), "not an hour: {waited:?}");
}

/// Without a `Retry-After` the forwarder's own backoff applies, jittered
/// to between half of `between_rounds` and all of it.
#[tokio::test]
async fn a_503_without_retry_after_waits_the_own_backoff() {
    let server = MockServer::start().await;
    let arrivals = answering_after(&server, 503, None).await;
    let waited =
        delivered_after(repository(&server, "2s"), &arrivals, Duration::from_secs(4)).await;
    assert!(
        waited >= Duration::from_secs(1),
        "half of between_rounds at least: {waited:?}"
    );
}

/// `Retry-After` has its meaning on a `503` or a `429` alone: on a `500`
/// the own backoff of 15 s or more applies, and the record stays spooled.
#[tokio::test]
async fn a_retry_after_on_another_status_is_not_honoured() {
    let server = MockServer::start().await;
    let arrivals = answering_after(&server, 500, Some("1".to_owned())).await;
    let forwarder = Forwarder::fhir_feed(Spool::in_memory(BOUNDS), repository(&server, "30s"));
    forwarder
        .submit(record("Qz7-retry-after-500"))
        .await
        .expect("stored");
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let failed = until(
        &forwarder,
        timing::deadline(Duration::from_secs(2)),
        |status| status.retries == 1,
    )
    .await;
    assert_eq!(1, failed.retries);
    tokio::time::sleep(Duration::from_secs(3)).await;
    let waiting = forwarder.status();
    running.abort();
    assert_eq!(
        1,
        arrivals.lock().expect("the arrivals").len(),
        "no second try yet"
    );
    assert_eq!(1, waiting.depth.waiting(), "the record stays spooled");
    assert_eq!(0, waiting.delivered);
}

/// The wait a repository asks for is the error's, on a `503` and a `429`,
/// and on no other status.
#[tokio::test]
async fn the_asked_wait_is_read_from_a_503_or_a_429_alone() {
    for (status, asked, expected) in [
        (503, Some("7"), Some(Duration::from_secs(7))),
        (429, Some("7"), Some(Duration::from_secs(7))),
        (503, None, None),
        (503, Some("soon"), None),
        (503, Some("0"), None),
        (500, Some("7"), None),
        (502, Some("7"), None),
        (408, Some("7"), None),
    ] {
        let server = MockServer::start().await;
        let template = match asked {
            Some(asked) => ResponseTemplate::new(status).insert_header("retry-after", asked),
            None => ResponseTemplate::new(status),
        };
        Mock::given(method("POST"))
            .and(path("/arr/AuditEvent"))
            .respond_with(template)
            .mount(&server)
            .await;
        let sent = repository(&server, "1s").send(&record("Qz7-asked")).await;
        let Err(error) = sent else {
            panic!("{status}: not accepted");
        };
        assert!(
            matches!(error, FeedError::Unavailable { .. }),
            "{status}: {error:?}"
        );
        assert_eq!(expected, error.retry_after(), "{status} {asked:?}");
    }
}
