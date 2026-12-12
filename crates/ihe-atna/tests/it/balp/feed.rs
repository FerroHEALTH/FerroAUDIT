// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The ATX: FHIR Feed: each stored record is posted to `[base]/AuditEvent`
//! as FHIR JSON (the `RESTful` ATNA supplement, ITI TF-2 §3.20.4.2), stays
//! spooled while the repository cannot take it (§3.20.4.1.1, which the
//! forwarder applies to the feed too), and a record the repository refuses is
//! quarantined so the drain goes on (§3.20.4.3.3). Records waiting together
//! go as one batch Bundle (§3.20.4.4), each judged by its entry of the
//! batch-response (§3.20.4.5).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ferrohealth_secret::secret_url::SecretUrl;
use ferrohealth_smart::config::endpoint::EndpointSection;
use ihe_atna::atna::feed::{FeedConfigError, FeedRepository};
use ihe_atna::atna::forwarder::Forwarder;
use ihe_atna::atna::spool::{Bounds, Content, QUARANTINE, Spool};
use ihe_atna::balp::{
    DESTINATION_ROLE, Direction, Entity, EventKind, Exchange, Outcome, Peer, REST, SEARCH,
    SOURCE_ROLE,
};
use secrecy::{ExposeSecret as _, SecretSlice, SecretString};
use url::Url;
use wiremock::matchers::{header, method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::observer;
use super::outbound::{cleartext, feed, retry, table};
use crate::atna::until;
use crate::timing;

const BOUNDS: Bounds = Bounds {
    max_messages: 16,
    max_bytes: 64 << 20,
    write_timeout: Duration::from_secs(10),
};

/// The timeout of each request to the repository.
const REQUEST: Duration = Duration::from_secs(2);

/// The wait between two rounds, the endpoint's `max_backoff`.
const RETRY_MAX: Duration = Duration::from_millis(400);

/// The longest one failed delivery may hold the forwarder: its one try and
/// the wait after it.
const FAILED_ATTEMPT: Duration = REQUEST.saturating_add(RETRY_MAX);

/// A search on the BALP Patient Query pattern.
fn kind() -> EventKind {
    EventKind {
        profile: "https://profiles.ihe.net/ITI/BALP/StructureDefinition/IHE.BasicAudit.PatientQuery",
        event_type: REST,
        subtypes: vec![SEARCH],
        action: "E",
        client: SOURCE_ROLE,
        server: DESTINATION_ROLE,
    }
}

/// The endpoint table of the repository at `server`'s `/arr/` base, over
/// clear text for the test: one try a round, each bounded by [`REQUEST`].
fn endpoint(server: &MockServer) -> EndpointSection {
    EndpointSection {
        timeout: "2s".parse().expect("a duration"),
        ..table(server)
    }
}

/// The repository at `server`'s `/arr/` base, over clear text for the test.
fn repository(server: &MockServer) -> FeedRepository {
    cleartext(&endpoint(server)).expect("a repository")
}

/// One synthetic ITI-83 record naming the patient `value`.
pub(super) fn record(value: &str) -> SecretSlice<u8> {
    Exchange {
        kind: kind(),
        recorded: jiff::Timestamp::UNIX_EPOCH,
        outcome: Outcome::Success,
        outcome_description: None,
        direction: Direction::Sent {
            server: Peer::server(&Url::parse("https://pix.example.org/fhir/").expect("a URL")),
        },
        on_behalf: ihe_atna::user::OnBehalfOf::System,
        entities: vec![Entity::Patient {
            system: Some("urn:oid:2.999.1".to_owned()),
            namespace: None,
            value: SecretString::from(value),
        }],
        security: Vec::new(),
    }
    .audit_event(&observer())
    .expect("a record")
    .into_bytes()
}

async fn answering(server: &MockServer, status: u16) {
    Mock::given(method("POST"))
        .and(path("/arr/AuditEvent"))
        .and(header("content-type", "application/fhir+json"))
        .respond_with(ResponseTemplate::new(status))
        .mount(server)
        .await;
}

/// A repository that answers `503` until `taking` is set and `201` from
/// then on, so no request finds the repository without an answer between
/// the two.
async fn answering_once_taking(server: &MockServer, taking: Arc<AtomicBool>) {
    Mock::given(method("POST"))
        .and(path("/arr/AuditEvent"))
        .and(header("content-type", "application/fhir+json"))
        .respond_with(move |_: &wiremock::Request| {
            ResponseTemplate::new(if taking.load(Ordering::SeqCst) {
                201
            } else {
                503
            })
        })
        .mount(server)
        .await;
}

#[tokio::test]
async fn a_stored_record_is_created_at_the_repository_as_fhir_json() {
    let server = MockServer::start().await;
    answering(&server, 201).await;
    let forwarder = Forwarder::fhir_feed(Spool::in_memory(BOUNDS), repository(&server));
    let sent = record("Qz7-feed-1");
    forwarder
        .submit(SecretSlice::from(sent.expose_secret().to_vec()))
        .await
        .expect("stored");
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let status = until(&forwarder, timing::deadline(REQUEST), |status| {
        status.delivered == 1
    })
    .await;
    running.abort();
    assert_eq!(1, status.delivered);
    assert_eq!(0, status.depth.messages);
    let received = server.received_requests().await.expect("requests");
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].body, sent.expose_secret());
}

#[tokio::test]
async fn a_repository_that_cannot_take_records_leaves_them_spooled_until_it_can() {
    let server = MockServer::start().await;
    let taking = Arc::new(AtomicBool::new(false));
    answering_once_taking(&server, Arc::clone(&taking)).await;
    let forwarder = Forwarder::fhir_feed(Spool::in_memory(BOUNDS), repository(&server));
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    for value in ["Qz7-feed-2", "Qz7-feed-3"] {
        forwarder.submit(record(value)).await.expect("stored");
    }
    let down = until(
        &forwarder,
        timing::deadline(FAILED_ATTEMPT.saturating_mul(2)),
        |status| status.retries >= 2,
    )
    .await;
    assert!(!down.reachable);
    assert_eq!(2, down.depth.waiting(), "nothing is dropped");
    assert_eq!(0, down.delivered);
    taking.store(true, Ordering::SeqCst);
    // The forwarder may be in a failing attempt: it ends that and its
    // backoff, then posts both records, each within the request timeout.
    let recovery = FAILED_ATTEMPT.saturating_add(REQUEST.saturating_mul(2));
    let up = until(&forwarder, timing::deadline(recovery), |status| {
        status.delivered == 2
    })
    .await;
    running.abort();
    assert_eq!(2, up.delivered, "delivered once the repository takes them");
    assert_eq!(0, up.depth.messages);
}

/// The endpoint's `retry` table makes one send a round: a try the
/// repository could not take is tried again within it, so the record is
/// delivered with no failed round counted.
#[tokio::test]
async fn a_try_that_fails_within_a_round_is_tried_again_in_it() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/arr/AuditEvent"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    answering(&server, 201).await;
    let section = EndpointSection {
        retry: retry(2, "20ms", "1s"),
        ..endpoint(&server)
    };
    let feed = cleartext(&section).expect("a repository");
    let forwarder = Forwarder::fhir_feed(Spool::in_memory(BOUNDS), feed);
    forwarder
        .submit(record("Qz7-feed-in-round"))
        .await
        .expect("stored");
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let status = until(
        &forwarder,
        timing::deadline(REQUEST.saturating_mul(2)),
        |status| status.delivered == 1,
    )
    .await;
    running.abort();
    assert_eq!(1, status.delivered);
    assert_eq!(0, status.retries, "no round failed");
    let received = server.received_requests().await.expect("requests");
    assert_eq!(2, received.len(), "the second try of the first round");
}

/// ITI TF-2 §3.20.4.1.1: a round of the endpoint's tries that fails gives no
/// record up; the next round starts and delivery goes on until it succeeds.
#[tokio::test]
async fn a_record_outlives_every_retry_round_until_the_repository_takes_it() {
    let server = MockServer::start().await;
    let taking = Arc::new(AtomicBool::new(false));
    answering_once_taking(&server, Arc::clone(&taking)).await;
    let section = EndpointSection {
        retry: retry(2, "20ms", "200ms"),
        ..endpoint(&server)
    };
    let feed = cleartext(&section).expect("a repository");
    let forwarder = Forwarder::fhir_feed(Spool::in_memory(BOUNDS), feed);
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    forwarder
        .submit(record("Qz7-feed-rounds"))
        .await
        .expect("stored");
    // Three rounds of two tries each, and the wait after each round.
    let round = REQUEST
        .saturating_mul(2)
        .saturating_add(Duration::from_millis(220));
    let down = until(
        &forwarder,
        timing::deadline(round.saturating_mul(3)),
        |status| status.retries >= 3,
    )
    .await;
    assert!(!down.reachable);
    assert_eq!(1, down.depth.waiting(), "no round gives the record up");
    assert_eq!(0, down.delivered);
    let tries = server.received_requests().await.expect("requests").len();
    assert!(tries >= 6, "two tries in each of three rounds: {tries}");
    taking.store(true, Ordering::SeqCst);
    let up = until(&forwarder, timing::deadline(round), |status| {
        status.delivered == 1
    })
    .await;
    running.abort();
    assert_eq!(1, up.delivered, "delivered once the repository takes it");
    assert_eq!(0, up.depth.messages);
}

#[tokio::test]
async fn a_refused_record_is_quarantined_and_the_drain_goes_on() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/arr/AuditEvent"))
        .respond_with(ResponseTemplate::new(400))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    answering(&server, 201).await;
    let directory = tempfile::tempdir().expect("a directory");
    let spool_dir = directory.path().join("feed-spool");
    let spool = Spool::open_for(&spool_dir, BOUNDS, Content::AuditEvents).expect("a spool");
    let forwarder = Forwarder::fhir_feed(spool, repository(&server));
    for value in ["Qz7-feed-4", "Qz7-feed-5"] {
        forwarder.submit(record(value)).await.expect("stored");
    }
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let status = until(
        &forwarder,
        timing::deadline(REQUEST.saturating_mul(2)),
        |status| status.delivered == 1 && status.depth.quarantined == 1,
    )
    .await;
    running.abort();
    assert_eq!(1, status.delivered, "the next record is delivered");
    assert_eq!(1, status.depth.quarantined, "the refused one is held");
    assert_eq!(
        1,
        std::fs::read_dir(spool_dir.join(QUARANTINE))
            .expect("the quarantine")
            .count()
    );
}

/// A batch-response with one status per entry, in order.
fn batch_response(statuses: &[&str]) -> ResponseTemplate {
    let entries: Vec<String> = statuses
        .iter()
        .map(|status| format!(r#"{{"response":{{"status":"{status}"}}}}"#))
        .collect();
    ResponseTemplate::new(200).set_body_raw(
        format!(
            r#"{{"resourceType":"Bundle","type":"batch-response","entry":[{}]}}"#,
            entries.join(",")
        ),
        "application/fhir+json",
    )
}

/// ITI TF-2 §3.20.4.4.2: the records waiting are posted to the FHIR base as
/// one Bundle of type batch, each entry a POST of an `AuditEvent`, and each is
/// counted delivered by its entry of the batch-response (§3.20.4.5.2).
#[tokio::test]
#[expect(
    clippy::disallowed_types,
    reason = "the test seam: the posted Bundle is read as a JSON value"
)]
async fn the_records_waiting_go_as_one_batch_bundle() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("^/arr/?$"))
        .and(header("content-type", "application/fhir+json"))
        .respond_with(batch_response(&[
            "201 Created",
            "201 Created",
            "201 Created",
        ]))
        .expect(1)
        .mount(&server)
        .await;
    let forwarder = Forwarder::fhir_feed(Spool::in_memory(BOUNDS), repository(&server));
    for value in ["Qz7-batch-1", "Qz7-batch-2", "Qz7-batch-3"] {
        forwarder.submit(record(value)).await.expect("stored");
    }
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let status = until(&forwarder, timing::deadline(REQUEST), |status| {
        status.delivered == 3
    })
    .await;
    running.abort();
    assert_eq!(3, status.delivered, "each record by its entry");
    assert_eq!(0, status.depth.messages);
    let received = server.received_requests().await.expect("requests");
    assert_eq!(1, received.len(), "one Bundle");
    let bundle: serde_json::Value = serde_json::from_slice(&received[0].body).expect("JSON");
    assert_eq!("Bundle", bundle["resourceType"], "a Bundle");
    assert_eq!("batch", bundle["type"], "of type batch");
    let entries = bundle["entry"].as_array().expect("entries");
    assert_eq!(3, entries.len(), "one entry per record");
    for entry in entries {
        assert_eq!("POST", entry["request"]["method"], "each a POST");
        assert_eq!(
            "AuditEvent", entry["resource"]["resourceType"],
            "of an AuditEvent"
        );
    }
}

/// ITI TF-2 §3.20.4.5.3: a partial success leaves each failed entry to the
/// client: a refused one is quarantined, the others are delivered.
#[tokio::test]
async fn an_entry_the_batch_response_refuses_is_quarantined_and_the_rest_delivered() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("^/arr/?$"))
        .respond_with(batch_response(&["201 Created", "400 Bad Request"]))
        .mount(&server)
        .await;
    let directory = tempfile::tempdir().expect("a directory");
    let spool_dir = directory.path().join("feed-spool");
    let spool = Spool::open_for(&spool_dir, BOUNDS, Content::AuditEvents).expect("a spool");
    let forwarder = Forwarder::fhir_feed(spool, repository(&server));
    for value in ["Qz7-batch-4", "Qz7-batch-5"] {
        forwarder.submit(record(value)).await.expect("stored");
    }
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let status = until(&forwarder, timing::deadline(REQUEST), |status| {
        status.delivered == 1 && status.depth.quarantined == 1
    })
    .await;
    running.abort();
    assert_eq!(1, status.delivered, "the accepted entry is delivered");
    assert_eq!(1, status.depth.quarantined, "the refused entry is held");
}

/// A repository that refuses the Bundle as a whole is sent each record on
/// its own (ITI TF-2 §3.20.4.2), so a repository without the batch
/// interaction still takes them.
#[tokio::test]
async fn a_bundle_refused_as_a_whole_is_sent_record_by_record() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex("^/arr/?$"))
        .respond_with(ResponseTemplate::new(405))
        .mount(&server)
        .await;
    answering(&server, 201).await;
    let forwarder = Forwarder::fhir_feed(Spool::in_memory(BOUNDS), repository(&server));
    for value in ["Qz7-batch-6", "Qz7-batch-7"] {
        forwarder.submit(record(value)).await.expect("stored");
    }
    let running = tokio::spawn(Arc::clone(&forwarder).run());
    let status = until(
        &forwarder,
        timing::deadline(REQUEST.saturating_mul(3)),
        |status| status.delivered == 2,
    )
    .await;
    running.abort();
    assert_eq!(2, status.delivered, "each record is created on its own");
}

#[tokio::test]
async fn a_spooled_file_that_is_no_audit_event_is_quarantined() {
    let directory = tempfile::tempdir().expect("a directory");
    let spool_dir = directory.path().join("feed-spool");
    let spool = Spool::open_for(&spool_dir, BOUNDS, Content::AuditEvents).expect("a spool");
    spool
        .push(SecretSlice::from(b"12 not a record".to_vec()))
        .await
        .expect("stored");
    spool.push(record("Qz7-feed-6")).await.expect("stored");
    let oldest = spool.oldest().await.expect("read").expect("a record");
    assert_eq!(1, oldest.sequence, "the frame is passed over");
    assert_eq!(1, spool.depth().quarantined);
}

#[tokio::test]
async fn a_repository_base_in_clear_text_or_with_a_query_is_refused() {
    let server = MockServer::start().await;
    let refused = |base: &str| {
        let section = EndpointSection {
            url: SecretUrl::new(base),
            ..endpoint(&server)
        };
        feed(&section).err()
    };
    assert_eq!(
        refused("http://arr.example.org/fhir/"),
        Some(FeedConfigError::Cleartext)
    );
    assert_eq!(
        refused("https://arr.example.org/fhir?x=1"),
        Some(FeedConfigError::Base)
    );
    assert_eq!(
        refused("tls://arr.example.org:6514"),
        Some(FeedConfigError::Base)
    );
    let section = EndpointSection {
        url: SecretUrl::new("https://arr.example.org/fhir"),
        ..endpoint(&server)
    };
    let accepted = feed(&section).expect("an https base");
    assert_eq!(
        accepted.endpoint().as_str(),
        "https://arr.example.org/fhir/AuditEvent"
    );
}

/// The bytes of a vendored file, by its path under `docs/specs`.
fn vendored_bytes(file: &str) -> Vec<u8> {
    let path: std::path::PathBuf = [env!("CARGO_MANIFEST_DIR"), "../../docs/specs", file]
        .iter()
        .collect();
    std::fs::read(&path).unwrap_or_else(|error| panic!("the vendored {} ({error})", path.display()))
}

#[test]
fn the_store_and_forward_the_spool_keeps_is_the_vendored_iti_20_text() {
    let page = String::from_utf8(vendored_bytes("ihe-atna/Volume2/ITI-20.html")).expect("UTF-8");
    assert!(page.contains("3.20.4.1.1 Trigger Events"));
    assert!(
        page.contains("the actor shall store the audit record locally and send it when it is able"),
        "ITI TF-2 §3.20.4.1.1, which the spool keeps"
    );
    let supplement = vendored_bytes("ihe-atna/IHE_ITI_Suppl_RESTful-ATNA.pdf");
    assert!(
        supplement.starts_with(b"%PDF"),
        "the supplement as published"
    );
    assert!(
        supplement
            .windows(31)
            .any(|window| window == b"IHE ITI RESTful ATNA Supplement"),
        "the RESTful ATNA supplement the FHIR Feed follows"
    );
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the test seam: the vendored capability statements are read as JSON values"
)]
fn the_feed_is_the_create_both_balp_capability_statements_name() {
    for file in [
        "ihe-balp/package/CapabilityStatement-IHE.BALP.AuditCreator.json",
        "ihe-balp/package/CapabilityStatement-IHE.BALP.ATNA.AuditRecordRepository.json",
    ] {
        let statement: serde_json::Value =
            serde_json::from_slice(&vendored_bytes(file)).expect("JSON");
        let creates = statement["rest"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|rest| rest["resource"].as_array().into_iter().flatten())
            .filter(|resource| resource["type"] == "AuditEvent")
            .flat_map(|resource| resource["interaction"].as_array().into_iter().flatten())
            .any(|interaction| interaction["code"] == "create");
        assert!(creates, "{file} names create on AuditEvent");
    }
}
