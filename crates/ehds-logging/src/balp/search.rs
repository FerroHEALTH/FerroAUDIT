// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The values of an access record's BALP `AuditEvent` that the ITI-81 token
//! and `address` parameters match (`RESTful` ATNA Rev. 3.6 §3.81.4.1.2.2),
//! read from the record with no `AuditEvent` written.
//!
//! [`search_facts_with`] builds the exchange of the record with what a
//! search fact reads alone: each agent's identifier and network, and each
//! entity's identifier, type and role, in the order [`super::exchange_with`]
//! writes them, with no `detail`, label, purpose or display.

use ihe_atna::balp::search::SearchFact;
use ihe_atna::balp::{
    Coded, DOMAIN_RESOURCE, Described, Direction, Entity, Exchange, NetworkAddress, OTHER,
    Observer, Peer, REQUEST_ID, SYSTEM_OBJECT, What,
};
use ihe_atna::user::{OnBehalfOf, User};
use secrecy::SecretString;

use super::{ObjectIds, data, is_uri, kind, patients};
use crate::record::{AccessRecord, Action, Outcome};

/// The search facts of the `AuditEvent` `record` is written as by
/// [`super::exchange_with`] with `endpoint` and `ids`, as `observer` records
/// it, read with no `AuditEvent` written.
#[must_use]
pub fn search_facts_with(
    record: &AccessRecord,
    endpoint: NetworkAddress,
    ids: &ObjectIds,
    observer: Observer,
) -> Vec<SearchFact<'static>> {
    let accessor = &record.accessor;
    let user = User::local(accessor.subject.clone())
        .with_issuer(accessor.issuer.clone())
        .with_client_id(accessor.client_id.clone())
        .with_organisation(accessor.provider.clone());
    let client = Peer {
        who: String::new(),
        network: record.request.client_address.map_or_else(
            || NetworkAddress::MachineName(String::from("unknown")),
            NetworkAddress::Ip,
        ),
    };
    Exchange {
        kind: kind(record),
        recorded: record.recorded,
        outcome: match record.outcome {
            Outcome::Success => ihe_atna::balp::Outcome::Success,
            Outcome::MinorFailure => ihe_atna::balp::Outcome::MinorFailure,
            Outcome::SeriousFailure => ihe_atna::balp::Outcome::SeriousFailure,
            Outcome::MajorFailure => ihe_atna::balp::Outcome::MajorFailure,
        },
        outcome_description: None,
        direction: Direction::Received { client, endpoint },
        on_behalf: OnBehalfOf::User(user),
        entities: entities(record, ids),
        security: Vec::new(),
    }
    .into_search_facts(observer)
}

/// The entities of `record` in the order [`super::exchange_with`] writes
/// them, each with its identifier, type and role alone.
fn entities(record: &AccessRecord, ids: &ObjectIds) -> Vec<Entity> {
    let request = &record.request;
    let mut entities: Vec<Entity> = request
        .id
        .iter()
        .map(|id| described(Some(id.clone()), REQUEST_ID))
        .collect();
    match record.action {
        Action::Query => entities.push(Entity::Query(SecretString::from(String::new()))),
        Action::Read | Action::Create | Action::Update | Action::Delete => {
            entities.push(Entity::Described(Described {
                what: Some(data(request.resource.as_deref(), &request.operation, ids)),
                role: Some(DOMAIN_RESOURCE),
                ..head(SYSTEM_OBJECT)
            }));
        }
    }
    entities.extend(patients(record).into_iter().map(|patient| {
        Entity::Patient {
            system: patient
                .namespace
                .as_deref()
                .filter(|namespace| is_uri(namespace))
                .map(str::to_owned),
            value: patient.value.clone(),
            namespace: None,
        }
    }));
    entities.extend(
        record
            .subject
            .ehrs
            .iter()
            .map(|ehr| described(Some(ehr.ehr_id.clone()), OTHER)),
    );
    entities.push(described(None, OTHER));
    entities.extend(
        record
            .origins
            .iter()
            .map(|origin| described(origin.key().map(str::to_owned), OTHER)),
    );
    let others = usize::from(record.accessor.relayed.is_some())
        + usize::from(crate::detail::has_accessor(&record.accessor))
        + usize::from(record.subject.population.is_some())
        + usize::from(record.emergency.is_some())
        + usize::from(record.inserted.is_some())
        + record.transformations.len();
    entities.extend((0..others).map(|_| described(None, OTHER)));
    entities
}

/// A described entity of type `kind`, named by the identifier `value` with
/// no system when it has one.
fn described(value: Option<String>, kind: Coded) -> Entity {
    Entity::Described(Described {
        what: value.map(|value| What::Identifier {
            system: None,
            value,
        }),
        ..head(kind)
    })
}

/// A described entity of type `kind` with nothing else.
fn head(kind: Coded) -> Described {
    Described {
        what: None,
        kind,
        role: None,
        name: None,
        description: None,
        details: Vec::new(),
        security_labels: Vec::new(),
    }
}
