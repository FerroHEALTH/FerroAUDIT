// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The search facts of an access record are those of the exchange it is
//! written as (`RESTful` ATNA Rev. 3.6 §3.81.4.1.2.2), read with no
//! `AuditEvent` written: over the records the other tests write and over
//! generated ones.

use std::net::{IpAddr, Ipv4Addr};

use ehds_logging::balp::search::search_facts_with;
use ehds_logging::balp::{ObjectIds, exchange_with};
use ehds_logging::record::{
    AccessRecord, Action, EhrAt, Insertion, Origin, Outcome, PatientIdentifier, PatientLookup,
    PopulationReason,
};
use ihe_atna::balp::{NetworkAddress, Observer};
use proptest::prelude::*;
use secrecy::SecretString;
use url::Url;

use super::{gateway, record};

fn observer() -> Observer {
    Observer {
        source_id: "gateway.example.org".to_owned(),
        site: None,
        host: NetworkAddress::host("gateway.example.org"),
        source_types: Vec::new(),
    }
}

fn identifiers() -> ObjectIds {
    ObjectIds::Identifiers {
        system: Some(Url::parse("urn:openehr:object-id").expect("a URI")),
    }
}

/// Whether the facts of `record` read with no exchange are the exchange's.
fn agree(record: &AccessRecord, ids: &ObjectIds) -> bool {
    let observer = observer();
    search_facts_with(record, gateway(), ids, observer.clone())
        == exchange_with(record, &gateway(), ids).into_search_facts(observer)
}

/// Every record the other BALP tests write, with each kind of entity a
/// record carries.
fn written_records() -> Vec<(&'static str, AccessRecord)> {
    let mut records = Vec::new();
    for action in [
        Action::Query,
        Action::Read,
        Action::Create,
        Action::Update,
        Action::Delete,
    ] {
        records.push(("plain", record(action, Outcome::Success)));
        records.push(("failed", record(action, Outcome::MinorFailure)));
    }
    let mut inserted = record(Action::Create, Outcome::Success);
    inserted.inserted = Some(Insertion::Representative);
    records.extend([
        ("bound", super::binding::bound_record()),
        ("emergency", super::emergency::emergency_record()),
        (
            "population",
            super::population::population_record(PopulationReason::OverLimit, Some(3)),
        ),
        ("relayed", super::relayed::relayed_record()),
        (
            "transformed",
            super::transformation::applying(vec![
                super::transformation::received(),
                super::transformation::received(),
            ]),
        ),
        ("inserted", inserted),
    ]);
    records
}

#[test]
fn the_facts_of_each_written_record_are_its_exchanges() {
    for (name, record) in written_records() {
        for ids in [ObjectIds::References, identifiers()] {
            assert!(agree(&record, &ids), "{name} {ids:?}: the facts differ");
        }
    }
}

fn any_text() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z0-9:./-]{0,12}",
        any::<String>(),
        Just("Patient/1".to_owned()),
        Just("Qz7\u{0}\u{1b}[31m\u{202e}".to_owned()),
    ]
}

fn any_patient() -> impl Strategy<Value = PatientIdentifier> {
    (
        proptest::option::of(prop_oneof![Just("urn:oid:2.999.1".to_owned()), any_text()]),
        any_text(),
    )
        .prop_map(|(namespace, value)| PatientIdentifier {
            namespace,
            value: SecretString::from(value),
        })
}

prop_compose! {
    fn any_record()(
        action in prop_oneof![
            Just(Action::Query),
            Just(Action::Read),
            Just(Action::Create),
            Just(Action::Update),
            Just(Action::Delete),
        ],
        failed in any::<bool>(),
        id in proptest::option::of(any_text()),
        resource in proptest::option::of(any_text()),
        operation_system in proptest::option::of(any_text()),
        operation in any_text(),
        patient in proptest::option::of(any_patient()),
        found in proptest::collection::vec(proptest::collection::vec(any_patient(), 0..3), 0..3),
        origins in proptest::collection::vec(
            (proptest::option::of(any_text()), proptest::option::of(any_text())),
            0..3,
        ),
        client_id in proptest::option::of(any_text()),
        issuer in proptest::option::of(any_text()),
        provider in proptest::option::of(any_text()),
        subject in any_text(),
        address in proptest::option::of(any::<u32>()),
    ) -> AccessRecord {
        let mut record = record(action, if failed { Outcome::SeriousFailure } else { Outcome::Success });
        record.request.id = id;
        record.request.resource = resource;
        record.request.operation_system = operation_system;
        record.request.operation = operation;
        record.request.client_address =
            address.map(|address| IpAddr::V4(Ipv4Addr::from(address)));
        record.subject.patient = patient;
        record.subject.ehrs = found
            .into_iter()
            .enumerate()
            .map(|(at, found)| EhrAt {
                endpoint: format!("node-{at}"),
                ehr_id: format!("ehr-{at}"),
                patient: PatientLookup::Found(found),
            })
            .collect();
        record.origins = origins
            .into_iter()
            .map(|(endpoint, system_id)| Origin {
                endpoint,
                system_id,
                ..record.origins[0].clone()
            })
            .collect();
        record.accessor.client_id = client_id;
        record.accessor.issuer = issuer;
        record.accessor.provider = provider;
        record.accessor.subject = subject;
        record
    }
}

proptest! {
    #[test]
    fn the_facts_of_any_record_are_its_exchanges(
        record in any_record(),
        identified in any::<bool>(),
    ) {
        let ids = if identified { identifiers() } else { ObjectIds::References };
        prop_assert!(agree(&record, &ids));
    }
}
