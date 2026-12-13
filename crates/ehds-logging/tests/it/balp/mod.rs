// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! An access record written as a BALP `AuditEvent` (BALP 1.1.4): the pattern
//! of its action, the person with the professional, the assurance level and
//! who acts, the client and the provider, the patient, and the Annex II 3.2
//! points in entities no pattern slice bounds; the patient and the person
//! reach the record and no `Debug`.
#![expect(
    clippy::disallowed_types,
    reason = "the test seam: the written record is read as a JSON value"
)]

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};

use ehds_logging::balp::{BalpSink, exchange};
use ehds_logging::category::PRIORITY_SYSTEM;
use ehds_logging::classify::{Basis, Evidence, RootObject};
use ehds_logging::label::LabelPolicy;
use ehds_logging::record::{
    AccessRecord, Accessor, Acting, Action, AssuranceLevel, CreatedEhr, DataSubject, EhrAt, Origin,
    Outcome, PatientIdentifier, PatientLookup, Professional, Purpose, Request, WrittenVersion,
};
use ehds_logging::regulatory::Regulatory;
use ehds_logging::retention::RetentionPolicy;
use ehds_logging::sink::AccessSink;
use ihe_atna::balp::{AuditError, AuditRecorder, Exchange, NetworkAddress, Observer, Reserved};
use secrecy::{ExposeSecret as _, SecretString};
use serde_json::Value;
use url::Url;

use super::support::{LAB_REPORT, map};

#[cfg(test)]
mod binding;
#[cfg(test)]
mod content;
#[cfg(test)]
mod data;
#[cfg(test)]
#[cfg(feature = "atna")]
mod dicom;
#[cfg(test)]
mod emergency;
#[cfg(test)]
mod fields;
#[cfg(test)]
mod inserted;
#[cfg(test)]
mod labels;
#[cfg(test)]
mod population;
#[cfg(test)]
mod relayed;
#[cfg(test)]
mod search;
#[cfg(test)]
mod transformation;

/// The synthetic values a record carries, each unlike any other text.
const PATIENT: &str = "Qz7-patient-41";
const SUBJECT: &str = "Qz7-subject-42";
const CLIENT: &str = "Qz7-client-43";
const PROVIDER: &str = "Qz7-provider-44";
const PROFESSIONAL: &str = "Qz7-professional-45";
const NAME: &str = "Qz7-name-47";
const IDENTIFIER: &str = "Qz7-identifier-48";
const TOKEN: &str = "Qz7-jti-49";
const PERMIT: &str = "Qz7-permit-50";
/// The code system the test records label an origin in.
const ORIGIN_SYSTEM: &str = "https://example.org/fhir/CodeSystem/access-log-origin";
const EHR_ID: &str = "7d44b88c-4199-4bad-97dc-d78268e01398";
const QUERY: &str = "SELECT c FROM EHR e CONTAINS COMPOSITION c WHERE \
                     e/ehr_status/subject/external_ref/id/value = 'Qz7-patient-41'";

pub(super) fn record(action: Action, outcome: Outcome) -> AccessRecord {
    let categories = map().classify(&Evidence::reached(
        Basis::Returned,
        vec![RootObject {
            template_id: Some(LAB_REPORT.to_owned()),
            ..RootObject::default()
        }],
    ));
    let retention =
        RetentionPolicy::default().retain(jiff::Timestamp::UNIX_EPOCH, &categories, ["node-a"]);
    let labels = labels().label(&categories, ["node-a"]);
    AccessRecord {
        action,
        recorded: jiff::Timestamp::UNIX_EPOCH,
        outcome,
        outcome_description: None,
        accessor: Accessor {
            issuer: Some("https://issuer.example.org".to_owned()),
            subject: SUBJECT.to_owned(),
            client_id: Some(CLIENT.to_owned()),
            audience: Some("https://gateway.example.org".to_owned()),
            provider: Some(PROVIDER.to_owned()),
            acting: Some(Acting::Person),
            assurance: Some(AssuranceLevel::Substantial),
            professional: Professional {
                name: Some(NAME.to_owned()),
                identifier: Some(IDENTIFIER.to_owned()),
            },
            alt_id: Some(PROFESSIONAL.to_owned()),
            purposes: vec![Purpose {
                system: Some("http://terminology.hl7.org/CodeSystem/v3-ActReason".to_owned()),
                code: "TREAT".to_owned(),
                text: None,
            }],
            policies: Vec::new(),
            relayed: None,
            roles: Vec::new(),
            token_id: None,
            binding: None,
            actors: Vec::new(),
            represents: None,
            acts_for: None,
            facilities: Vec::new(),
        },
        subject: DataSubject {
            patient: Some(PatientIdentifier {
                namespace: Some("urn:oid:2.999.1".to_owned()),
                value: SecretString::from(PATIENT),
            }),
            ehrs: vec![EhrAt {
                endpoint: "node-a".to_owned(),
                ehr_id: EHR_ID.to_owned(),
                patient: PatientLookup::RequestNamed,
            }],
            population: None,
        },
        categories,
        delivered: Some(1),
        origin_count: None,
        origins: vec![Origin {
            endpoint: Some("node-a".to_owned()),
            node: Some("cdr-a".to_owned()),
            system_id: Some("cdr-a.example.org".to_owned()),
            status: Some("active".to_owned()),
            rows: Some(1),
            version: None,
            created_ehr: None,
            categories: None,
        }],
        request: Request {
            id: Some("Qz7-request-46".to_owned()),
            operation: "query_execute_adhoc_query".to_owned(),
            operation_system: None,
            resource: None,
            query: Some(SecretString::from(QUERY)),
            stored_query: None,
            client_address: Some(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7))),
            correlation: None,
        },
        retention,
        labels,
        emergency: None,
        inserted: None,
        transformations: Vec::new(),
        regulatory: Regulatory::default(),
    }
}

/// The labels of the test records: each category by its own code, each origin
/// by its endpoint in [`ORIGIN_SYSTEM`].
fn labels() -> LabelPolicy {
    LabelPolicy::declare(
        Some(ORIGIN_SYSTEM),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &map(),
    )
    .expect("the test labels")
}

pub(super) fn gateway() -> NetworkAddress {
    NetworkAddress::uri(&Url::parse("https://gateway.example.org/").expect("a URL"))
}

fn written(record: &AccessRecord) -> Value {
    let observer = Observer {
        source_id: "gateway.example.org".to_owned(),
        site: None,
        host: NetworkAddress::host("gateway.example.org"),
        source_types: Vec::new(),
    };
    let bytes = exchange(record, &gateway())
        .audit_event(&observer)
        .expect("a record")
        .into_bytes();
    crate::support::emit(bytes.expose_secret());
    serde_json::from_slice(bytes.expose_secret()).expect("JSON")
}

fn profile(record: &Value) -> Option<&str> {
    record["meta"]["profile"][0].as_str()
}

fn entity<'a>(record: &'a Value, name: &str) -> Vec<&'a Value> {
    record["entity"]
        .as_array()
        .expect("entities")
        .iter()
        .filter(|entity| entity["name"] == name)
        .collect()
}

fn details<'a>(entity: &'a Value, kind: &str) -> Vec<&'a str> {
    entity["detail"]
        .as_array()
        .map(|details| {
            details
                .iter()
                .filter(|detail| detail["type"] == kind)
                .filter_map(|detail| detail["valueString"].as_str())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_patient_query_is_the_patient_query_pattern_with_its_query() {
    let written = written(&record(Action::Query, Outcome::Success));
    assert_eq!(
        profile(&written),
        Some("https://profiles.ihe.net/ITI/BALP/StructureDefinition/IHE.BasicAudit.PatientQuery")
    );
    assert_eq!(written["action"], "E");
    assert_eq!(written["subtype"][0]["code"], "search");
    let entities = written["entity"].as_array().expect("entities");
    assert!(
        entities
            .iter()
            .any(|entity| entity["role"]["code"] == "24" && entity["query"].is_string()),
        "entity:query"
    );
    assert!(
        entities
            .iter()
            .any(|entity| entity["what"]["identifier"]["value"] == PATIENT),
        "entity:patient"
    );
    assert!(
        entities
            .iter()
            .any(|entity| entity["type"]["code"] == "XrequestId"),
        "entity:transaction"
    );
}

#[test]
fn each_action_is_written_as_its_pattern() {
    for (action, code, subtype, pattern) in [
        (Action::Read, "R", "read", "PatientRead"),
        (Action::Create, "C", "create", "PatientCreate"),
        (Action::Update, "U", "update", "PatientUpdate"),
        (Action::Delete, "D", "delete", "PatientDelete"),
    ] {
        let written = written(&record(action, Outcome::Success));
        assert_eq!(written["action"], code, "{action:?}");
        assert_eq!(written["subtype"][0]["code"], subtype, "{action:?}");
        assert_eq!(
            profile(&written).map(|url| url.rsplit('.').next()),
            Some(Some(pattern)),
            "{action:?}"
        );
    }
}

/// An access whose patient the record cannot name, such as one by `ehr_id`
/// whose patient was not found, claims the plain `RESTful` pattern of its
/// action (BALP 1.1.4 `IHE.BasicAudit.Read`, `.Create`, `.Update` and
/// `.Delete`, which have no `entity:patient`).
#[test]
fn an_access_that_names_no_patient_is_written_as_its_plain_pattern() {
    for (action, pattern) in [
        (Action::Read, "Read"),
        (Action::Create, "Create"),
        (Action::Update, "Update"),
        (Action::Delete, "Delete"),
    ] {
        let mut access = read_by_ehr_id(PatientLookup::NotFound);
        access.action = action;
        let written = written(&access);
        assert!(patient_values(&written).is_empty(), "{action:?}");
        assert_eq!(
            profile(&written),
            Some(
                format!(
                    "https://profiles.ihe.net/ITI/BALP/StructureDefinition/IHE.BasicAudit.{pattern}"
                )
                .as_str()
            ),
            "{action:?}"
        );
    }
}

#[test]
fn a_failed_delete_claims_no_pattern() {
    let written = written(&record(Action::Delete, Outcome::MinorFailure));
    assert!(
        written.pointer("/meta/profile").is_none(),
        "the Delete pattern fixes outcome 0"
    );
    assert_eq!(written["outcome"], "4");
}

/// BALP 1.1.4: every `RESTful` pattern fixes `outcome` to `0`, so no failed
/// access claims one.
#[test]
fn a_failed_access_claims_no_pattern() {
    for action in [
        Action::Query,
        Action::Read,
        Action::Create,
        Action::Update,
        Action::Delete,
    ] {
        let written = written(&record(action, Outcome::SeriousFailure));
        assert!(
            written.pointer("/meta/profile").is_none(),
            "{action:?}: the pattern fixes outcome 0"
        );
        assert_eq!(written["outcome"], "8");
    }
}

/// BALP 1.1.4 `BasicAuditEntityType`: the request id's type carries the
/// display the code system gives `XrequestId`.
#[test]
fn the_request_id_carries_its_code_systems_display() {
    let written = written(&record(Action::Read, Outcome::Success));
    let transaction = written["entity"]
        .as_array()
        .expect("entities")
        .iter()
        .find(|entity| entity["type"]["code"] == "XrequestId")
        .expect("entity:transaction");
    assert_eq!(
        transaction["type"]["display"],
        "transport specific unique identifier where http X-Request-Id is used"
    );
}

#[test]
fn a_delete_names_one_application_agent() {
    let written = written(&record(Action::Delete, Outcome::Success));
    let applications = written["agent"]
        .as_array()
        .expect("agents")
        .iter()
        .filter(|agent| agent["type"]["coding"][0]["code"] == "110150")
        .count();
    assert_eq!(applications, 1, "IHE.BasicAudit.Delete agent:client 1..1");
}

#[test]
fn the_person_the_provider_and_the_client_are_named() {
    let written = written(&record(Action::Read, Outcome::Success));
    let agents = written["agent"].as_array().expect("agents");
    let person = agents
        .iter()
        .find(|agent| agent["type"]["coding"][0]["code"] == "IRCP")
        .expect("agent:user");
    assert_eq!(person["who"]["identifier"]["value"], SUBJECT);
    assert_eq!(person["altId"], PROFESSIONAL);
    assert_eq!(person["purposeOfUse"][0]["coding"][0]["code"], "TREAT");
    assert!(
        agents
            .iter()
            .any(|agent| agent["who"]["identifier"]["value"] == PROVIDER),
        "Annex II 3.2(a): the provider"
    );
    assert!(
        agents
            .iter()
            .any(|agent| agent["network"]["address"] == "192.0.2.7"),
        "the client's address"
    );
}

#[test]
fn the_categories_and_the_origins_ride_in_their_own_entities() {
    let written = written(&record(Action::Query, Outcome::Success));
    let categories = entity(&written, "ehds-categories");
    let [categories] = categories.as_slice() else {
        panic!("one categories entity, got {categories:?}");
    };
    assert_eq!(categories["type"]["code"], "4");
    assert_eq!(
        details(categories, "ehds-category"),
        [format!("{PRIORITY_SYSTEM}|Laboratory-Reports")]
    );
    assert_eq!(
        details(categories, "ehds-category-basis"),
        [format!("{PRIORITY_SYSTEM}|Laboratory-Reports:returned")]
    );
    assert_eq!(
        details(categories, "ehds-category-version"),
        [format!("{PRIORITY_SYSTEM}|1.0.0-ballot")]
    );
    assert_eq!(details(categories, "template-id"), [LAB_REPORT]);
    assert_eq!(details(categories, "category-map-digest"), ["sha256:test"]);
    assert_eq!(details(categories, "delivered"), ["1"]);
    let origins = entity(&written, "origin");
    let [origin] = origins.as_slice() else {
        panic!("one origin, got {origins:?}");
    };
    assert_eq!(origin["what"]["identifier"]["value"], "node-a");
    assert_eq!(details(origin, "node"), ["cdr-a"]);
    assert_eq!(details(origin, "status"), ["active"]);
    let ehrs = entity(&written, "ehr");
    assert_eq!(ehrs.len(), 1);
    assert_eq!(ehrs[0]["what"]["identifier"]["value"], EHR_ID);
}

/// A routed read by `ehr_id` whose patient the identity service found:
/// `found` patients, the `ehr_id` at `node-a`.
fn read_by_ehr_id(found: PatientLookup) -> AccessRecord {
    let mut record = record(Action::Read, Outcome::Success);
    record.subject.patient = None;
    record.subject.ehrs = vec![EhrAt {
        endpoint: "node-a".to_owned(),
        ehr_id: EHR_ID.to_owned(),
        patient: found,
    }];
    record
}

fn patient(namespace: &str, value: &str) -> PatientIdentifier {
    PatientIdentifier {
        namespace: Some(namespace.to_owned()),
        value: SecretString::from(value),
    }
}

/// The `entity:patient` identifier values of `written`.
fn patient_values(written: &Value) -> Vec<&str> {
    written["entity"]
        .as_array()
        .expect("entities")
        .iter()
        .filter(|entity| entity["role"]["code"] == "1" && entity["type"]["code"] == "1")
        .filter_map(|entity| entity["what"]["identifier"]["value"].as_str())
        .collect()
}

/// Regulation (EU) 2025/327 Art 9(1); IHE `RESTful` ATNA §3.81.4.1.2.2: the
/// patient found behind the `ehr_id` is written as the request's patient is,
/// so a `patient.identifier` search finds the access, and the read claims
/// the `PatientRead` pattern.
#[test]
fn a_patient_found_behind_the_ehr_id_is_the_records_patient() {
    let written = written(&read_by_ehr_id(PatientLookup::Found(vec![patient(
        "urn:oid:2.999.1",
        PATIENT,
    )])));
    assert_eq!(patient_values(&written), [PATIENT]);
    let patients: Vec<&Value> = written["entity"]
        .as_array()
        .expect("entities")
        .iter()
        .filter(|entity| entity["what"]["identifier"]["value"] == PATIENT)
        .collect();
    assert_eq!(
        patients[0]["what"]["identifier"]["system"],
        "urn:oid:2.999.1"
    );
    assert_eq!(
        profile(&written),
        Some("https://profiles.ihe.net/ITI/BALP/StructureDefinition/IHE.BasicAudit.PatientRead")
    );
    let ehrs = entity(&written, "ehr");
    assert_eq!(details(ehrs[0], "patient-lookup"), ["found"]);
}

/// A patient the service names in two namespaces is written twice, and the
/// read claims the plain pattern, whose slices bound no patient.
#[test]
fn several_patients_are_each_written_under_the_plain_pattern() {
    let written = written(&read_by_ehr_id(PatientLookup::Found(vec![
        patient("urn:oid:2.999.1", PATIENT),
        patient("urn:oid:2.999.2", "Qz7-other-61"),
        patient("urn:oid:2.999.1", PATIENT),
    ])));
    let mut values = patient_values(&written);
    values.sort_unstable();
    assert_eq!(values, ["Qz7-other-61", PATIENT]);
    assert_eq!(
        profile(&written),
        Some("https://profiles.ihe.net/ITI/BALP/StructureDefinition/IHE.BasicAudit.Read")
    );
}

/// A patient not named is said so on the `ehr` entity, which keeps the
/// `ehr_id` an `entity.identifier` search finds; the access is recorded all
/// the same.
#[test]
fn a_patient_not_named_is_said_so_beside_the_ehr_id() {
    for (lookup, code) in [
        (PatientLookup::NotFound, "not-found"),
        (PatientLookup::Unavailable, "unavailable"),
        (PatientLookup::NotConfigured, "not-configured"),
        (PatientLookup::Unsupported, "unsupported"),
    ] {
        let written = written(&read_by_ehr_id(lookup));
        assert!(patient_values(&written).is_empty(), "{code}");
        let ehrs = entity(&written, "ehr");
        let [ehr] = ehrs.as_slice() else {
            panic!("one ehr entity, got {ehrs:?}");
        };
        assert_eq!(ehr["what"]["identifier"]["value"], EHR_ID, "{code}");
        assert_eq!(details(ehr, "patient-lookup"), [code]);
        assert_eq!(
            profile(&written),
            Some("https://profiles.ihe.net/ITI/BALP/StructureDefinition/IHE.BasicAudit.Read"),
            "{code}"
        );
    }
}

#[test]
fn a_patient_lookup_shows_no_identifier_in_debug() {
    let lookup = PatientLookup::Found(vec![patient("urn:oid:2.999.1", PATIENT)]);
    let shown = format!(
        "{lookup:?} {:?}",
        read_by_ehr_id(lookup.clone()).subject.ehrs
    );
    assert!(!shown.contains(PATIENT), "{shown}");
    assert!(!shown.contains(EHR_ID), "{shown}");
    assert!(shown.contains("Found(1)"), "{shown}");
}

/// Regulation (EU) 2025/327 Art 9(2) and Annex II 3.4: the record states the
/// years it is kept, the first date it may be deleted on and what called for
/// the period, so the repository that stores it can apply it.
#[test]
fn the_record_states_how_long_it_is_kept() {
    let written = written(&record(Action::Query, Outcome::Success));
    let categories = entity(&written, "ehds-categories");
    let [categories] = categories.as_slice() else {
        panic!("one categories entity, got {categories:?}");
    };
    assert_eq!(details(categories, "ehds-retention-years"), ["3"]);
    assert_eq!(details(categories, "ehds-retention-ends"), ["1973-01-02"]);
    assert_eq!(details(categories, "ehds-retention-ground"), ["default"]);
}

/// The `agent:user` of `written`.
fn person(written: &Value) -> &Value {
    written["agent"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|agent| agent["type"]["coding"][0]["code"] == "IRCP")
        .expect("agent:user")
}

/// The extensions of `agent` whose `url` ends in `name`.
fn extensions<'a>(agent: &'a Value, name: &str) -> Vec<&'a Value> {
    let url = format!("https://profiles.ihe.net/ITI/BALP/StructureDefinition/{name}");
    agent["extension"]
        .as_array()
        .map(|extensions| {
            extensions
                .iter()
                .filter(|extension| extension["url"] == url.as_str())
                .collect()
        })
        .unwrap_or_default()
}

/// Annex II 3.2(b) and BALP 1.1.4 §3:5.7.5.4: the person's agent names the
/// professional by `who.display` and an `ihe-otherId` typed `NPI`, the
/// assurance level in `ihe-assuranceLevel`, and who acts as its `role`.
#[test]
fn the_persons_agent_carries_the_professional_the_level_and_who_acts() {
    let written = written(&record(Action::Query, Outcome::Success));
    let person = person(&written);
    assert_eq!(person["who"]["identifier"]["value"], SUBJECT);
    assert_eq!(person["who"]["display"], NAME);
    let identifiers = extensions(person, "ihe-otherId");
    let [identifier] = identifiers.as_slice() else {
        panic!("one otherId, got {identifiers:?}");
    };
    assert_eq!(identifier["valueIdentifier"]["value"], IDENTIFIER);
    assert_eq!(
        identifier["valueIdentifier"]["type"]["coding"][0]["code"],
        "NPI"
    );
    let levels = extensions(person, "ihe-assuranceLevel");
    let [level] = levels.as_slice() else {
        panic!("one assurance level, got {levels:?}");
    };
    assert_eq!(
        level["valueCodeableConcept"]["coding"][0]["code"],
        "http://eidas.europa.eu/LoA/substantial",
        "Regulation (EU) No 910/2014 Art 8(2)(b), the IANA Level of Assurance Profiles registry"
    );
    assert_eq!(
        level["valueCodeableConcept"]["coding"][0]["system"],
        "urn:ietf:rfc:3986"
    );
    assert_eq!(person["role"][0]["coding"][0]["code"], "person");
}

#[test]
fn a_client_acting_for_the_professional_is_written_as_a_client() {
    let mut record = record(Action::Query, Outcome::Success);
    record.accessor.acting = Some(Acting::Client);
    let written = written(&record);
    let person = person(&written);
    assert_eq!(person["role"][0]["coding"][0]["code"], "client");
    assert_eq!(
        person["who"]["display"], NAME,
        "the professional it acts for"
    );
}

/// Each eIDAS level of Regulation (EU) No 910/2014 Art 8(2) is coded by its
/// URI in the IANA Level of Assurance Profiles registry (RFC 6711), in the
/// URI system the HL7 OID registry names for FHIR (`urn:ietf:rfc:3986`).
#[test]
fn every_level_is_coded_by_its_eidas_uri() {
    for (level, uri) in [
        (AssuranceLevel::Low, "http://eidas.europa.eu/LoA/low"),
        (
            AssuranceLevel::Substantial,
            "http://eidas.europa.eu/LoA/substantial",
        ),
        (AssuranceLevel::High, "http://eidas.europa.eu/LoA/high"),
    ] {
        assert_eq!(level.uri(), uri);
        let mut record = record(Action::Query, Outcome::Success);
        record.accessor.assurance = Some(level);
        let written = written(&record);
        let levels = extensions(person(&written), "ihe-assuranceLevel");
        let [extension] = levels.as_slice() else {
            panic!("one assurance level, got {levels:?}");
        };
        let codings = extension["valueCodeableConcept"]["coding"]
            .as_array()
            .expect("codings");
        let [coding] = codings.as_slice() else {
            panic!("one coding, got {codings:?}");
        };
        assert_eq!(coding["system"], "urn:ietf:rfc:3986", "{level:?}");
        assert_eq!(coding["code"], uri, "{level:?}");
    }
}

#[test]
fn an_access_with_no_established_level_writes_none() {
    let mut record = record(Action::Query, Outcome::Success);
    record.accessor.assurance = None;
    record.accessor.professional = Professional::default();
    let written = written(&record);
    let person = person(&written);
    assert!(
        person.get("extension").is_none(),
        "no level and no identifier is inferred: {person}"
    );
    assert!(person["who"].get("display").is_none(), "{person}");
    assert_eq!(person["role"][0]["coding"][0]["code"], "person");
}

/// Annex II 3.2(b): the professional and the level are in the
/// person's agent and in no other part of the record.
#[test]
fn no_other_part_of_the_record_carries_the_professional_or_the_level() {
    let mut written = written(&record(Action::Query, Outcome::Success));
    let agents = written["agent"].as_array_mut().expect("agents");
    agents.retain(|agent| agent["type"]["coding"][0]["code"] != "IRCP");
    let rest = written.to_string();
    for value in [
        NAME,
        IDENTIFIER,
        "substantial",
        "eidas.europa.eu",
        "ihe-assuranceLevel",
        "ihe-otherId",
    ] {
        assert!(!rest.contains(value), "{value} outside agent:user: {rest}");
    }
}

/// A data permit the access was authorised under (Regulation (EU) 2025/327
/// Art 68) is an `agent:user` `policy` after the token's `jti` (FHIR R4
/// `AuditEvent.agent.policy`), and the record claims no OAuth pattern, which
/// fixes that `policy` to the `jti` alone (BALP 1.1.4
/// `OAUTHaccessTokenUse.Comprehensive`, `agent:oUser.policy` `1..1`).
#[test]
fn a_data_permit_is_the_persons_policy_after_the_token() {
    let mut record = record(Action::Query, Outcome::Success);
    record.accessor.token_id = Some(TOKEN.to_owned());
    record.accessor.policies = vec![PERMIT.to_owned()];
    let permitted = written(&record);
    assert_eq!(
        person(&permitted)["policy"],
        serde_json::json!([TOKEN, PERMIT]),
        "{permitted}"
    );
    assert!(
        permitted["meta"]["profile"]
            .as_array()
            .expect("profiles")
            .iter()
            .all(|profile| !profile.as_str().unwrap_or_default().contains("OAUTH")),
        "{permitted}"
    );
    assert!(
        permitted["agent"]
            .as_array()
            .expect("agents")
            .iter()
            .filter(|agent| agent["type"]["coding"][0]["code"] != "IRCP")
            .all(|agent| agent.get("policy").is_none()),
        "the permit is the person's alone: {permitted}"
    );

    record.accessor.policies = Vec::new();
    let tokened = written(&record);
    assert_eq!(person(&tokened)["policy"], serde_json::json!([TOKEN]));
    assert!(
        tokened["meta"]["profile"]
            .as_array()
            .expect("profiles")
            .iter()
            .any(|profile| profile.as_str().unwrap_or_default().contains("OAUTH")),
        "the token alone keeps the pattern: {tokened}"
    );
}

#[test]
fn no_debug_shows_the_patient_the_person_or_an_id() {
    let mut record = record(Action::Query, Outcome::Success);
    record.accessor.policies = vec![PERMIT.to_owned()];
    let shown = format!("{record:?} {:?}", exchange(&record, &gateway()));
    for value in [
        PATIENT,
        SUBJECT,
        CLIENT,
        PROVIDER,
        PROFESSIONAL,
        NAME,
        IDENTIFIER,
        LAB_REPORT,
        EHR_ID,
        PERMIT,
    ] {
        assert!(!shown.contains(value), "{value} in {shown}");
    }
}

/// A recorder that keeps every exchange, or refuses every one.
#[derive(Default)]
struct Kept {
    refuse: bool,
    kept: Mutex<Vec<Exchange>>,
}

#[derive(Debug, thiserror::Error)]
#[error("the spool is full")]
struct Full;

#[async_trait::async_trait]
impl AuditRecorder for Kept {
    async fn record(&self, exchange: Exchange) -> Result<(), AuditError> {
        if self.refuse {
            return Err(AuditError(Box::new(Full)));
        }
        self.kept.lock().expect("kept").push(exchange);
        Ok(())
    }
}

#[tokio::test]
async fn the_sink_hands_the_record_to_the_recorder_and_reports_its_refusal() {
    let kept = Arc::new(Kept::default());
    let recorder: Arc<dyn AuditRecorder> = kept.clone();
    let sink = BalpSink::new(recorder, gateway());
    sink.store(record(Action::Read, Outcome::Success))
        .await
        .expect("stored");
    assert_eq!(kept.kept.lock().expect("kept").len(), 1);
    let refusing = BalpSink::new(
        Arc::new(Kept {
            refuse: true,
            ..Kept::default()
        }),
        gateway(),
    );
    assert!(
        refusing
            .store(record(Action::Read, Outcome::Success))
            .await
            .is_err(),
        "a record the recorder refuses is an error, never a success"
    );
}

/// A recorder whose bounded store has no room left.
struct NoPlace;

#[async_trait::async_trait]
impl AuditRecorder for NoPlace {
    async fn record(&self, _exchange: Exchange) -> Result<(), AuditError> {
        Ok(())
    }

    async fn reserve(&self) -> Result<Option<Box<dyn Reserved>>, AuditError> {
        Err(AuditError(Box::new(Full)))
    }
}

#[tokio::test]
async fn a_reservation_is_refused_when_the_recorder_has_no_place_and_filled_otherwise() {
    assert!(
        BalpSink::new(Arc::new(NoPlace), gateway())
            .reserve()
            .await
            .is_err(),
        "a sink with no place refuses before the access is made"
    );
    let kept = Arc::new(Kept::default());
    let recorder: Arc<dyn AuditRecorder> = kept.clone();
    let reserved = BalpSink::new(recorder, gateway())
        .reserve()
        .await
        .expect("a recorder with no bounded store reserves nothing and takes the record");
    assert_eq!(kept.kept.lock().expect("kept").len(), 0);
    reserved
        .store(record(Action::Create, Outcome::Success))
        .await
        .expect("stored");
    assert_eq!(kept.kept.lock().expect("kept").len(), 1);
}

/// The record of a create whose origin's answer said `version`.
fn created(version: &WrittenVersion) -> AccessRecord {
    let mut record = record(Action::Create, Outcome::Success);
    for origin in &mut record.origins {
        origin.version = Some(version.clone());
    }
    record
}

#[test]
fn the_version_a_write_left_is_named_on_its_origin() {
    let uid = "8849182c-82ad-4088-a07f-48ead4180515::cdr-a.example.org::2";
    let written = written(&created(&WrittenVersion::Named(uid.to_owned())));
    let origins = entity(&written, "origin");
    let [origin] = origins.as_slice() else {
        panic!("one origin, got {origins:?}");
    };
    assert_eq!(details(origin, "written-version"), [uid]);
    assert_eq!(
        details(origin, "written-version-unread"),
        Vec::<&str>::new()
    );
}

#[test]
fn a_version_the_answer_did_not_tell_is_said_so_and_names_nothing() {
    for (version, why) in [
        (WrittenVersion::Unnamed, "unnamed"),
        (WrittenVersion::Malformed, "malformed"),
    ] {
        let written = written(&created(&version));
        let origins = entity(&written, "origin");
        let [origin] = origins.as_slice() else {
            panic!("one origin, got {origins:?}");
        };
        assert_eq!(details(origin, "written-version-unread"), [why]);
        assert_eq!(details(origin, "written-version"), Vec::<&str>::new());
    }
}

#[test]
fn a_record_of_no_write_names_no_version() {
    let written = written(&record(Action::Read, Outcome::Success));
    for origin in entity(&written, "origin") {
        assert_eq!(details(origin, "written-version"), Vec::<&str>::new());
        assert_eq!(
            details(origin, "written-version-unread"),
            Vec::<&str>::new()
        );
    }
}

#[test]
fn a_written_version_shows_no_id_in_debug() {
    let uid = "8849182c-82ad-4088-a07f-48ead4180515::cdr-a.example.org::2";
    let shown = format!("{:?}", WrittenVersion::Named(uid.to_owned()));
    assert!(!shown.contains(uid), "{shown}");
}

#[test]
fn the_ehr_a_create_left_is_named_on_its_origin_or_said_unread() {
    let ehr_id = "7d44b88c-4199-4bad-97dc-d78268e01398";
    for (created, named, why) in [
        (CreatedEhr::Named(ehr_id.to_owned()), vec![ehr_id], vec![]),
        (CreatedEhr::Unnamed, vec![], vec!["unnamed"]),
        (CreatedEhr::Malformed, vec![], vec!["malformed"]),
    ] {
        let mut record = record(Action::Create, Outcome::Success);
        for origin in &mut record.origins {
            origin.created_ehr = Some(created.clone());
        }
        let written = written(&record);
        let origins = entity(&written, "origin");
        let [origin] = origins.as_slice() else {
            panic!("one origin, got {origins:?}");
        };
        assert_eq!(details(origin, "created-ehr"), named, "{created:?}");
        assert_eq!(details(origin, "created-ehr-unread"), why, "{created:?}");
    }
    let shown = format!("{:?}", CreatedEhr::Named(ehr_id.to_owned()));
    assert!(!shown.contains(ehr_id), "{shown}");
}
