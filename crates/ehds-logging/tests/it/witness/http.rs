// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The witness's HTTP surface: each deposit outcome answered with its
//! status and body, the fetch's query read, paged and refused, and each
//! answer read back by the client half into the server's own types.

use std::time::Duration;

use std::num::NonZeroUsize;

use ehds_logging::witness::http::{
    DepositAnswer, HeldCheckpoint, JSON, MAX_COUNT, PATH, PROBLEM, Page, Problem, WitnessRefusal,
    deposit, deposit_path, fetch, fetch_path, read_deposit, read_page,
};
use ehds_logging::witness::{Depositor, StoreError, SystemId};
use http::{HeaderValue, StatusCode};
use jiff::Timestamp;

use super::{Memory, SYSTEM, cdr, checkpoint, witness};

#[tokio::test]
async fn a_held_deposit_answers_201_with_the_checkpoint_as_received() {
    let witness = witness(Memory::default());
    let body = checkpoint(SYSTEM, 7, "aa11");
    let answer = deposit(&witness, &cdr(), &body).await;
    assert_eq!(answer.status, StatusCode::CREATED);
    assert_eq!(answer.content_type, JSON);
    let held: HeldCheckpoint = serde_json::from_slice(&answer.body).unwrap();
    assert_eq!(held.system_id, SYSTEM);
    assert_eq!(held.sequence, 7);
    assert_eq!(held.depositor, "client-cdr");
    assert_eq!(
        held.received,
        "2026-12-03T10:00:00Z".parse::<Timestamp>().unwrap()
    );
    assert_eq!(held.checkpoint.get().as_bytes(), body.as_slice());
    let again = deposit(&witness, &cdr(), &body).await;
    assert_eq!(again.status, StatusCode::OK);
}

#[tokio::test]
async fn a_contradiction_answers_409_with_the_held_checkpoint() {
    let witness = witness(Memory::default());
    let first = checkpoint(SYSTEM, 7, "aa11");
    deposit(&witness, &cdr(), &first).await;
    let answer = deposit(&witness, &cdr(), &checkpoint(SYSTEM, 7, "bb22")).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert_eq!(answer.content_type, PROBLEM);
    let problem: Problem = serde_json::from_slice(&answer.body).unwrap();
    assert_eq!(
        (problem.kind.as_str(), problem.status),
        ("about:blank", 409)
    );
    assert_eq!(problem.title, "Conflict");
    assert!(problem.detail.contains("sequence 7"), "{}", problem.detail);
    let held = problem.held.expect("the held checkpoint rides on the 409");
    assert_eq!(held.checkpoint.get().as_bytes(), first.as_slice());
}

#[tokio::test]
async fn each_refusal_answers_its_status_as_problem_details() {
    let witness = witness(Memory::default());
    let cases: [(&[u8], Depositor, StatusCode); 5] = [
        (b"{not json", cdr(), StatusCode::BAD_REQUEST),
        (&[0xff, 0xfe], cdr(), StatusCode::BAD_REQUEST),
        (
            br#"{"_type":"ACCESS_LOG_CHECKPOINT"}"#,
            cdr(),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            &checkpoint(SYSTEM, 0, "aa11"),
            cdr(),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            &checkpoint(SYSTEM, 1, "aa11"),
            Depositor::new("client-other"),
            StatusCode::FORBIDDEN,
        ),
    ];
    for (body, depositor, status) in cases {
        let answer = deposit(&witness, &depositor, body).await;
        assert_eq!(answer.status, status);
        assert_eq!(answer.content_type, PROBLEM);
        let problem: Problem = serde_json::from_slice(&answer.body).unwrap();
        assert_eq!(problem.status, status.as_u16());
        assert!(problem.held.is_none());
    }
    assert_eq!(witness.store().refusals.lock().unwrap().len(), 5);
}

#[tokio::test]
async fn a_store_that_cannot_answer_is_a_503() {
    let witness = witness(Memory {
        down: true,
        ..Memory::default()
    });
    let answer = deposit(&witness, &cdr(), &checkpoint(SYSTEM, 1, "aa11")).await;
    assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE);
    let fetched = fetch(&witness, "system_id=cdr.example.org").await;
    assert_eq!(fetched.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(fetched.content_type, PROBLEM);
}

#[tokio::test]
async fn a_store_that_names_its_wait_sends_retry_after_rounded_up() {
    let witness = witness(Memory {
        down: true,
        wait: Some(Duration::from_millis(2500)),
        ..Memory::default()
    });
    let deposited = deposit(&witness, &cdr(), &checkpoint(SYSTEM, 1, "aa11")).await;
    assert_eq!(deposited.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(deposited.retry_after, Some(Duration::from_millis(2500)));
    assert_eq!(
        deposited.retry_after_value(),
        Some(HeaderValue::from(3_u64))
    );
    let fetched = fetch(&witness, "system_id=cdr.example.org").await;
    assert_eq!(fetched.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(fetched.retry_after_value(), Some(HeaderValue::from(3_u64)));
}

#[tokio::test]
async fn a_store_that_names_no_wait_sends_no_retry_after() {
    let witness = witness(Memory {
        down: true,
        ..Memory::default()
    });
    let deposited = deposit(&witness, &cdr(), &checkpoint(SYSTEM, 1, "aa11")).await;
    assert_eq!(deposited.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(deposited.retry_after_value(), None);
    let fetched = fetch(&witness, "system_id=cdr.example.org").await;
    assert_eq!(fetched.retry_after_value(), None);
}

#[tokio::test]
async fn only_a_503_carries_a_wait() {
    let witness = witness(Memory::default());
    let held = deposit(&witness, &cdr(), &checkpoint(SYSTEM, 1, "aa11")).await;
    assert_eq!(held.status, StatusCode::CREATED);
    assert_eq!(held.retry_after, None);
    let refused = deposit(&witness, &cdr(), b"{").await;
    assert_eq!(refused.retry_after, None);
}

#[test]
fn a_store_error_keeps_its_wait() {
    let wait = Duration::from_secs(30);
    assert_eq!(
        StoreError::unavailable_for("busy", wait).retry_after(),
        Some(wait)
    );
    assert_eq!(StoreError::new("busy").retry_after(), None);
}

#[tokio::test]
async fn fetch_pages_in_sequence_order_and_names_the_next_page() {
    let witness = witness(Memory::default());
    for sequence in [3, 1, 2] {
        deposit(&witness, &cdr(), &checkpoint(SYSTEM, sequence, "ee55")).await;
    }
    let first = fetch(&witness, "system_id=cdr.example.org&_count=2").await;
    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(first.content_type, JSON);
    let page: Page = serde_json::from_slice(&first.body).unwrap();
    assert_eq!(page.system_id, SYSTEM);
    let sequences: Vec<i64> = page.checkpoints.iter().map(|c| c.sequence).collect();
    assert_eq!(sequences, vec![1, 2]);
    assert_eq!(page.next, Some(3));
    let rest = fetch(&witness, "system_id=cdr.example.org&from=3&_count=2").await;
    let page: Page = serde_json::from_slice(&rest.body).unwrap();
    let sequences: Vec<i64> = page.checkpoints.iter().map(|c| c.sequence).collect();
    assert_eq!(sequences, vec![3]);
    assert_eq!(page.next, None, "a page that is not full is the last");
}

#[tokio::test]
async fn fetch_reads_a_percent_encoded_system_id() {
    let witness = witness(Memory::default());
    deposit(&witness, &cdr(), &checkpoint(SYSTEM, 1, "aa11")).await;
    let answer = fetch(&witness, "system_id=cdr%2Eexample%2Eorg").await;
    let page: Page = serde_json::from_slice(&answer.body).unwrap();
    assert_eq!(page.checkpoints.len(), 1);
}

#[tokio::test]
async fn fetch_refuses_a_query_it_cannot_read() {
    let witness = witness(Memory::default());
    let too_many = format!("system_id=a&_count={}", MAX_COUNT + 1);
    for query in [
        "",
        "system_id=",
        "from=1",
        "system_id=a&system_id=b",
        "system_id=a&from=x",
        "system_id=a&_count=0",
        too_many.as_str(),
        "system_id=a&patient=1",
    ] {
        let answer = fetch(&witness, query).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{query:?}");
        assert_eq!(answer.content_type, PROBLEM);
        let problem: Problem = serde_json::from_slice(&answer.body).unwrap();
        assert_eq!(problem.status, 400);
    }
}

/// The member names of the JSON object `body`, sorted.
fn members(body: &[u8]) -> Vec<String> {
    let map: std::collections::BTreeMap<String, Box<serde_json::value::RawValue>> =
        serde_json::from_slice(body).unwrap();
    map.into_keys().collect()
}

#[tokio::test]
async fn a_client_reads_a_held_and_an_already_held_deposit_into_the_server_type() {
    let witness = witness(Memory::default());
    let body = checkpoint(SYSTEM, 7, "aa11");
    let created = deposit(&witness, &cdr(), &body).await;
    assert_eq!(
        members(&created.body),
        [
            "checkpoint",
            "depositor",
            "received",
            "sequence",
            "system_id"
        ]
    );
    let DepositAnswer::Held(held) = read_deposit(created.status, &created.body).unwrap() else {
        panic!("a 201 reads as held");
    };
    assert_eq!(held.checkpoint.get().as_bytes(), body.as_slice());
    assert_eq!(held.read_checkpoint().unwrap().digest, "aa11");
    assert_eq!(
        serde_json::to_vec(&held).unwrap(),
        created.body,
        "the client re-encodes the server's bytes"
    );
    let again = deposit(&witness, &cdr(), &body).await;
    assert_eq!(
        read_deposit(again.status, &again.body).unwrap(),
        DepositAnswer::AlreadyHeld(held)
    );
}

#[tokio::test]
async fn a_client_reads_a_contradiction_with_the_held_checkpoint() {
    let witness = witness(Memory::default());
    let first = checkpoint(SYSTEM, 7, "aa11");
    deposit(&witness, &cdr(), &first).await;
    let answer = deposit(&witness, &cdr(), &checkpoint(SYSTEM, 7, "bb22")).await;
    assert_eq!(
        members(&answer.body),
        ["detail", "held", "status", "title", "type"]
    );
    let refused = read_deposit(answer.status, &answer.body).unwrap_err();
    let WitnessRefusal::Contradiction(problem) = refused else {
        panic!("a 409 reads as a contradiction, got {refused:?}");
    };
    assert_eq!(problem.status, 409);
    assert_eq!(problem.kind, "about:blank");
    let held = problem
        .held
        .as_ref()
        .expect("the held checkpoint rides on the 409");
    assert_eq!(held.checkpoint.get().as_bytes(), first.as_slice());
    assert_eq!(serde_json::to_vec(&*problem).unwrap(), answer.body);
}

#[tokio::test]
async fn a_client_reads_each_refusal_and_an_unavailable_store() {
    let open = witness(Memory::default());
    let not_permitted = deposit(
        &open,
        &Depositor::new("client-other"),
        &checkpoint(SYSTEM, 1, "aa11"),
    )
    .await;
    let refused = read_deposit(not_permitted.status, &not_permitted.body).unwrap_err();
    assert!(
        matches!(&refused, WitnessRefusal::Refused(problem) if problem.status == 403 && problem.held.is_none()),
        "{refused:?}"
    );
    assert_eq!(
        members(&not_permitted.body),
        ["detail", "status", "title", "type"]
    );
    let down = witness(Memory {
        down: true,
        ..Memory::default()
    });
    let answer = deposit(&down, &cdr(), &checkpoint(SYSTEM, 1, "aa11")).await;
    assert!(matches!(
        read_deposit(answer.status, &answer.body),
        Err(WitnessRefusal::Unavailable(_))
    ));
    let fetched = fetch(&down, "system_id=cdr.example.org").await;
    assert!(matches!(
        read_page(fetched.status, &fetched.body),
        Err(WitnessRefusal::Unavailable(_))
    ));
}

#[test]
fn a_client_refuses_an_answer_outside_the_contract() {
    assert!(matches!(
        read_deposit(StatusCode::IM_A_TEAPOT, b"{}"),
        Err(WitnessRefusal::Unexpected { status }) if status == StatusCode::IM_A_TEAPOT
    ));
    assert!(matches!(
        read_deposit(StatusCode::CREATED, b"{}"),
        Err(WitnessRefusal::Unreadable { .. })
    ));
    assert!(matches!(
        read_page(StatusCode::CONFLICT, b"not json"),
        Err(WitnessRefusal::Unreadable { .. })
    ));
}

#[tokio::test]
async fn a_client_reads_a_page_through_the_path_it_built() {
    let witness = witness(Memory::default());
    for sequence in [2, 1] {
        deposit(&witness, &cdr(), &checkpoint(SYSTEM, sequence, "ee55")).await;
    }
    let path = fetch_path(
        "/audit/",
        &SystemId::new(SYSTEM),
        1,
        NonZeroUsize::new(1).unwrap(),
    );
    assert_eq!(
        path,
        "/audit/access-log-checkpoints?system_id=cdr.example.org&from=1&_count=1"
    );
    let (route, query) = path.split_once('?').unwrap();
    assert_eq!(route, deposit_path("/audit"));
    assert!(route.ends_with(PATH));
    let answer = fetch(&witness, query).await;
    assert_eq!(members(&answer.body), ["checkpoints", "next", "system_id"]);
    let page: Page = read_page(answer.status, &answer.body).unwrap();
    assert_eq!(page.next, Some(2));
    assert_eq!(page.checkpoints.len(), 1);
    assert_eq!(serde_json::to_vec(&page).unwrap(), answer.body);
}

#[test]
fn the_fetch_path_percent_encodes_its_values() {
    let path = fetch_path(
        "https://witness.example.org",
        &SystemId::new("cdr one&two"),
        -5,
        NonZeroUsize::new(10).unwrap(),
    );
    assert_eq!(
        path,
        "https://witness.example.org/access-log-checkpoints?system_id=cdr+one%26two&from=-5&_count=10"
    );
}

#[test]
fn a_problem_without_held_reads_and_writes_without_it() {
    let problem: Problem = serde_json::from_str(
        r#"{"type":"about:blank","title":"Forbidden","status":403,"detail":"no"}"#,
    )
    .unwrap();
    assert_eq!(problem.held, None);
    assert!(!serde_json::to_string(&problem).unwrap().contains("held"));
}
