// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The search facts of an exchange are the values its written `AuditEvent`
//! carries at each element an ITI-81 token or `address` parameter matches
//! (`RESTful` ATNA Rev. 3.6 §3.81.4.1.2.2), in the resource's order: over the
//! pinned exchanges of `rendering` and over generated ones.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use fhir_types::r4::audit_event::AuditEvent;
use fhir_types::r4::coding::Coding;
use fhir_types::r4::identifier::Identifier;
use fhir_types::r4::reference::Reference;
use ihe_atna::balp::search::{SearchElement, SearchFact};
use ihe_atna::balp::{
    APPLICATION, CUSTODIAN, Coded, DESTINATION_ROLE, Described, Direction, Entity, EventKind,
    Exchange, NetworkAddress, Observer, Outcome, PATIENT_ROLE, Peer, REST, SOURCE_ROLE, What,
};
use ihe_atna::user::{AccessToken, OnBehalfOf, User};
use proptest::prelude::*;
use secrecy::SecretString;
use url::Url;

/// One fact as owned text.
type Fact = (SearchElement, Option<String>, Option<String>);

fn owned(fact: SearchFact<'_>) -> Fact {
    let (element, system, value) = fact.into_parts();
    (
        element,
        system.map(std::borrow::Cow::into_owned),
        value.map(std::borrow::Cow::into_owned),
    )
}

fn coding(element: SearchElement, coding: &Coding) -> Fact {
    (
        element,
        coding.system.as_ref().and_then(|s| s.value.clone()),
        coding.code.as_ref().and_then(|c| c.value.clone()),
    )
}

fn identifier(element: SearchElement, identifier: &Identifier) -> Fact {
    (
        element,
        identifier.system.as_ref().and_then(|s| s.value.clone()),
        identifier.value.as_ref().and_then(|v| v.value.clone()),
    )
}

fn identified(reference: Option<&Reference>) -> Option<&Identifier> {
    reference.and_then(|reference| reference.identifier.as_deref())
}

/// The facts read off the written resource, in its order.
fn read(resource: &AuditEvent) -> Vec<Fact> {
    let mut facts = vec![coding(SearchElement::Type, &resource.r#type)];
    facts.extend(
        resource
            .subtype
            .iter()
            .map(|subtype| coding(SearchElement::Subtype, subtype)),
    );
    for agent in &resource.agent {
        if let Some(who) = identified(agent.who.as_ref()) {
            facts.push(identifier(SearchElement::AgentIdentifier, who));
        }
        if let Some(address) = agent.network.as_ref().and_then(|n| n.address.as_ref()) {
            facts.push((SearchElement::AgentAddress, None, address.value.clone()));
        }
    }
    if let Some(observer) = identified(Some(&resource.source.observer)) {
        facts.push(identifier(SearchElement::SourceIdentifier, observer));
    }
    for entity in &resource.entity {
        let role = entity.role.as_ref();
        if let Some(what) = identified(entity.what.as_ref()) {
            let patient = role.is_some_and(|role| {
                role.system.as_ref().and_then(|s| s.value.as_deref())
                    == Some(PATIENT_ROLE.system.as_ref())
                    && role.code.as_ref().and_then(|c| c.value.as_deref())
                        == Some(PATIENT_ROLE.code.as_ref())
            });
            if patient {
                facts.push(identifier(SearchElement::PatientIdentifier, what));
            }
            facts.push(identifier(SearchElement::EntityIdentifier, what));
        }
        if let Some(kind) = &entity.r#type {
            facts.push(coding(SearchElement::EntityType, kind));
        }
        if let Some(role) = role {
            facts.push(coding(SearchElement::EntityRole, role));
        }
    }
    facts
}

/// The facts of `exchange`, as owned text.
fn facts(exchange: &Exchange, observer: &Observer) -> Vec<Fact> {
    exchange
        .clone()
        .into_search_facts(observer.clone())
        .into_iter()
        .map(owned)
        .collect()
}

#[test]
fn the_facts_of_each_pinned_exchange_are_read_off_its_resource() {
    for (name, exchange, observer) in super::rendering::cases() {
        let resource = exchange.audit_event_resource(&observer).into_resource();
        assert!(
            facts(&exchange, &observer) == read(&resource),
            "{name}: the facts differ from the resource's"
        );
    }
}

#[test]
fn a_patient_identifier_is_an_entity_identifier_too() {
    for (name, exchange, observer) in super::rendering::cases() {
        let facts = facts(&exchange, &observer);
        for (at, fact) in facts.iter().enumerate() {
            if fact.0 == SearchElement::PatientIdentifier {
                let next = facts.get(at + 1).expect("a fact follows");
                assert_eq!(next.0, SearchElement::EntityIdentifier, "{name}");
                assert_eq!((&next.1, &next.2), (&fact.1, &fact.2), "{name}");
            }
        }
    }
}

#[test]
fn debug_shows_no_value() {
    let exchange = Exchange {
        entities: vec![Entity::Patient {
            system: Some("urn:oid:1.2.3".to_owned()),
            value: SecretString::from("Qz7-patient-77"),
            namespace: None,
        }],
        ..exchange_of(Direction::Decided {
            client: peer("Qz7-client", NetworkAddress::host("192.0.2.1")),
        })
    };
    let observer = observer("Qz7-source", NetworkAddress::host("198.51.100.1"));
    let shown = format!("{:?}", exchange.into_search_facts(observer));
    for value in ["Qz7-patient-77", "urn:oid:1.2.3", "Qz7-source", "192.0.2.1"] {
        assert!(!shown.contains(value), "Debug shows {value}");
    }
}

fn peer(who: &str, network: NetworkAddress) -> Peer {
    Peer {
        who: who.to_owned(),
        network,
    }
}

fn observer(source_id: &str, host: NetworkAddress) -> Observer {
    Observer {
        source_id: source_id.to_owned(),
        site: None,
        host,
        source_types: Vec::new(),
    }
}

fn exchange_of(direction: Direction) -> Exchange {
    Exchange {
        kind: EventKind {
            profile: "",
            event_type: REST,
            subtypes: Vec::new(),
            action: "R",
            client: SOURCE_ROLE,
            server: DESTINATION_ROLE,
        },
        recorded: jiff::Timestamp::UNIX_EPOCH,
        outcome: Outcome::Success,
        outcome_description: None,
        direction,
        on_behalf: OnBehalfOf::System,
        entities: Vec::new(),
        security: Vec::new(),
    }
}

/// Text that may hold any character, the ones the escape rewrites among them.
fn any_text() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z0-9:./-]{0,12}",
        any::<String>(),
        Just("Qz7\u{0}\u{1b}[31m\u{202e}\u{2028}".to_owned()),
    ]
}

fn any_coded() -> impl Strategy<Value = Coded> {
    prop_oneof![
        Just(PATIENT_ROLE),
        Just(REST),
        Just(APPLICATION),
        (any_text(), any_text(), any_text()).prop_map(|(s, c, d)| Coded::new(s, c, d)),
    ]
}

fn any_address() -> impl Strategy<Value = NetworkAddress> {
    prop_oneof![
        any_text().prop_map(NetworkAddress::MachineName),
        any::<u32>().prop_map(|ip| NetworkAddress::Ip(IpAddr::V4(Ipv4Addr::from(ip)))),
        any::<u128>().prop_map(|ip| NetworkAddress::Ip(IpAddr::V6(Ipv6Addr::from(ip)))),
        "[a-z]{1,8}".prop_map(|host| NetworkAddress::uri(
            &Url::parse(&format!("https://{host}.example/fhir")).expect("a URL")
        )),
    ]
}

fn any_peer() -> impl Strategy<Value = Peer> {
    (any_text(), any_address()).prop_map(|(who, network)| Peer { who, network })
}

fn any_direction() -> impl Strategy<Value = Direction> {
    prop_oneof![
        any_peer().prop_map(|server| Direction::Sent { server }),
        (any_peer(), any_address())
            .prop_map(|(client, endpoint)| Direction::Received { client, endpoint }),
        any_peer().prop_map(|client| Direction::Decided { client }),
    ]
}

fn any_user() -> impl Strategy<Value = OnBehalfOf> {
    (
        any_text(),
        proptest::option::of(any_text()),
        proptest::option::of(any_text()),
        proptest::option::of(any_text()),
        proptest::option::of(any_text()),
    )
        .prop_map(|(subject, issuer, client, organisation, token)| {
            OnBehalfOf::User(
                User::local(subject)
                    .with_issuer(issuer)
                    .with_client_id(client)
                    .with_organisation(organisation)
                    .with_token(token.map(AccessToken::Jwt)),
            )
        })
}

fn any_entity() -> impl Strategy<Value = Entity> {
    prop_oneof![
        any_text().prop_map(|query| Entity::Query(SecretString::from(query))),
        (
            proptest::option::of(any_text()),
            any_text(),
            proptest::option::of(any_text())
        )
            .prop_map(|(system, value, namespace)| Entity::Patient {
                system,
                value: SecretString::from(value),
                namespace,
            }),
        any_text().prop_map(|reference| Entity::PatientReference(SecretString::from(reference))),
        (
            proptest::option::of(any_text()),
            any_coded(),
            proptest::option::of(any_coded())
        )
            .prop_map(|(reference, kind, role)| Entity::Resource {
                reference,
                resource_type: "Observation",
                kind,
                role,
                name: None,
                query: None,
            }),
        (
            prop_oneof![
                Just(None),
                (proptest::option::of(any_text()), any_text())
                    .prop_map(|(system, value)| Some(What::Identifier { system, value })),
                any_text().prop_map(|reference| Some(What::Reference {
                    reference,
                    resource_type: None,
                })),
            ],
            any_coded(),
            proptest::option::of(any_coded()),
        )
            .prop_map(|(what, kind, role)| Entity::Described(Described {
                what,
                kind,
                role,
                name: None,
                description: None,
                details: Vec::new(),
                security_labels: Vec::new(),
            })),
    ]
}

fn any_exchange() -> impl Strategy<Value = Exchange> {
    (
        any_coded(),
        proptest::collection::vec(any_coded(), 0..3),
        prop_oneof![Just(SOURCE_ROLE), Just(APPLICATION)],
        prop_oneof![Just(DESTINATION_ROLE), Just(CUSTODIAN)],
        any_direction(),
        prop_oneof![Just(OnBehalfOf::System), any_user()],
        proptest::collection::vec(any_entity(), 0..5),
    )
        .prop_map(
            |(event_type, subtypes, client, server, direction, on_behalf, entities)| Exchange {
                kind: EventKind {
                    event_type,
                    subtypes,
                    client,
                    server,
                    ..exchange_of(direction.clone()).kind
                },
                direction,
                on_behalf,
                entities,
                ..exchange_of(Direction::Decided {
                    client: peer("", NetworkAddress::host("")),
                })
            },
        )
}

fn any_observer() -> impl Strategy<Value = Observer> {
    (any_text(), any_address()).prop_map(|(source_id, host)| Observer {
        source_id,
        site: None,
        host,
        source_types: Vec::new(),
    })
}

proptest! {
    #[test]
    fn the_facts_of_any_exchange_are_read_off_its_resource(
        exchange in any_exchange(),
        observer in any_observer(),
    ) {
        let resource = exchange.audit_event_resource(&observer).into_resource();
        prop_assert!(facts(&exchange, &observer) == read(&resource));
    }
}
