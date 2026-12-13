// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The values of an exchange's `AuditEvent` that the ITI-81 token and
//! `address` parameters match, read from the [`Exchange`] with no resource
//! written.
//!
//! A repository that indexes its records for ITI-81 (`RESTful` ATNA Rev. 3.6
//! §3.81.4.1.2.2) needs these values of each record it stores. Each
//! [`SearchFact`] is the value [`Exchange::audit_event_resource`] writes at
//! its element, escaped as the record escapes it, in the resource's order:
//! `type`, `subtype`, each agent, `source`, each entity.

use std::borrow::Cow;
use std::fmt;

use super::{
    APPLICATION, Coded, Direction, Entity, Exchange, NetworkAddress, Observer, PATIENT_ROLE,
    PERSON, QUERY_ROLE, SYSTEM_OBJECT, What,
};
use secrecy::ExposeSecret as _;

use crate::redact::REDACTED;
use crate::user::User;

/// An element of an `AuditEvent` an ITI-81 token or `address` parameter
/// matches (`RESTful` ATNA Rev. 3.6 §3.81.4.1.2.2, FHIR R4 `AuditEvent`
/// search parameters).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SearchElement {
    /// `type`, which `type` matches.
    Type,
    /// One `subtype`, which `subtype` matches.
    Subtype,
    /// `agent.who.identifier`, which `agent.identifier` matches.
    AgentIdentifier,
    /// `agent.network.address`, which `address` matches.
    AgentAddress,
    /// `source.observer.identifier`, which `source.identifier` matches.
    SourceIdentifier,
    /// `entity.what.identifier` of an entity in the patient role (`1`,
    /// `object-role`), which `patient.identifier` matches.
    PatientIdentifier,
    /// `entity.what.identifier`, which `entity.identifier` matches.
    EntityIdentifier,
    /// `entity.type`, which `entity-type` matches.
    EntityType,
    /// `entity.role`, which `entity-role` matches.
    EntityRole,
}

/// One value of an exchange's `AuditEvent` at a [`SearchElement`]: the
/// system and the code of a coding, the system and the value of an
/// identifier, or an address with no system.
///
/// A value may be a patient identifier, so `Debug` shows the element alone.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchFact<'a> {
    element: SearchElement,
    system: Option<Cow<'a, str>>,
    value: Option<Cow<'a, str>>,
}

impl<'a> SearchFact<'a> {
    /// The fact of `value` in `system` at `element`.
    #[must_use]
    pub fn new(
        element: SearchElement,
        system: Option<Cow<'a, str>>,
        value: Option<Cow<'a, str>>,
    ) -> Self {
        Self {
            element,
            system,
            value,
        }
    }

    /// The element.
    #[must_use]
    pub fn element(&self) -> SearchElement {
        self.element
    }

    /// The `system` of the coding or the identifier, when it names one.
    #[must_use]
    pub fn system(&self) -> Option<&str> {
        self.system.as_deref()
    }

    /// The code, the identifier's value or the address.
    #[must_use]
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    /// The element, the system and the value.
    #[must_use]
    pub fn into_parts(self) -> (SearchElement, Option<Cow<'a, str>>, Option<Cow<'a, str>>) {
        (self.element, self.system, self.value)
    }
}

impl fmt::Debug for SearchFact<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SearchFact")
            .field("element", &self.element)
            .field("system", &self.system.as_ref().map(|_| REDACTED))
            .field("value", &self.value.as_ref().map(|_| REDACTED))
            .finish()
    }
}

impl Exchange {
    /// The [`SearchFact`]s of the `AuditEvent` of this exchange as `observer`
    /// records it: what [`Exchange::audit_event_resource`] writes at each
    /// [`SearchElement`], in the resource's order, with no resource written.
    #[must_use]
    pub fn search_facts<'a>(&'a self, observer: &'a Observer) -> Vec<SearchFact<'a>> {
        let mut facts = Vec::with_capacity(
            self.kind
                .subtypes
                .len()
                .saturating_add(self.entities.len().saturating_mul(3))
                .saturating_add(8),
        );
        facts.push(coded(SearchElement::Type, &self.kind.event_type));
        facts.extend(
            self.kind
                .subtypes
                .iter()
                .map(|subtype| coded(SearchElement::Subtype, subtype)),
        );
        // The agents in the order the resource writes them: the two systems, each with
        // its network when it has one, then the agents that name the user.
        let (first, second) = match &self.direction {
            Direction::Sent { server } => (Some(&observer.host), Some(&server.network)),
            Direction::Received { client, endpoint } => (Some(&client.network), Some(endpoint)),
            Direction::Decided { client } => (Some(&client.network), None),
        };
        facts.extend(first.into_iter().chain(second).map(address));
        if let Some(user) = self.on_behalf.user() {
            user_facts(user, self.kind.client != APPLICATION, &mut facts);
        }
        facts.push(SearchFact::new(
            SearchElement::SourceIdentifier,
            None,
            Some(escaped(&observer.source_id)),
        ));
        for entity in &self.entities {
            entity_facts(entity, &mut facts);
        }
        facts
    }
}

/// The identifiers of the agents that name `user`: the user's own, their
/// application's when `named_client` and the token names one, and their
/// organisation's.
fn user_facts<'a>(user: &'a User, named_client: bool, facts: &mut Vec<SearchFact<'a>>) {
    let agent = |system: Option<&'a str>, value: &'a str| {
        SearchFact::new(
            SearchElement::AgentIdentifier,
            system.map(escaped),
            Some(escaped(value)),
        )
    };
    facts.push(agent(user.issuer(), user.subject()));
    if named_client && let Some(client_id) = user.client_id() {
        facts.push(agent(None, client_id));
    }
    if let Some(organisation) = user.organisation() {
        facts.push(agent(None, organisation));
    }
}

// The codings an entity form fixes, as statics a fact may borrow from: a `Coded` constant
// carries a `Cow`, so a reference to one is a temporary.
static QUERY_TYPE: Coded = SYSTEM_OBJECT;
static QUERY: Coded = QUERY_ROLE;
static PATIENT_TYPE: Coded = PERSON;
static PATIENT: Coded = PATIENT_ROLE;

/// An entity's `what.identifier`, its system and its value, when it has one.
type Identified<'a> = Option<(Option<&'a str>, &'a str)>;

/// The facts of one entity: its identifier, as a patient's too when it is in
/// the patient role, its type and its role.
fn entity_facts<'a>(entity: &'a Entity, facts: &mut Vec<SearchFact<'a>>) {
    let (identifier, kind, role): (Identified<'a>, &'a Coded, Option<&'a Coded>) = match entity {
        Entity::Query(_) => (None, &QUERY_TYPE, Some(&QUERY)),
        Entity::Patient { system, value, .. } => (
            Some((system.as_deref(), value.expose_secret())),
            &PATIENT_TYPE,
            Some(&PATIENT),
        ),
        Entity::PatientReference(_) => (None, &PATIENT_TYPE, Some(&PATIENT)),
        Entity::Resource { kind, role, .. } => (None, kind, role.as_ref()),
        Entity::Described(described) => (
            match &described.what {
                Some(What::Identifier { system, value }) => Some((system.as_deref(), value)),
                Some(What::Reference { .. }) | None => None,
            },
            &described.kind,
            described.role.as_ref(),
        ),
    };
    let role = role.map(|role| coded(SearchElement::EntityRole, role));
    if let Some((system, value)) = identifier {
        let fact = |element| SearchFact::new(element, system.map(escaped), Some(escaped(value)));
        if role.as_ref().is_some_and(is_patient_role) {
            facts.push(fact(SearchElement::PatientIdentifier));
        }
        facts.push(fact(SearchElement::EntityIdentifier));
    }
    facts.push(coded(SearchElement::EntityType, kind));
    facts.extend(role);
}

/// Whether the `entity.role` fact `role` is the patient role, `1` of
/// `object-role`, compared as the record writes it.
fn is_patient_role(role: &SearchFact<'_>) -> bool {
    role.system() == Some(&PATIENT_ROLE.system) && role.value() == Some(&PATIENT_ROLE.code)
}

/// The fact of `code` at `element`.
fn coded(element: SearchElement, code: &Coded) -> SearchFact<'_> {
    SearchFact::new(
        element,
        Some(escaped(&code.system)),
        Some(escaped(&code.code)),
    )
}

/// The `agent.network.address` fact of `address`.
fn address(address: &NetworkAddress) -> SearchFact<'_> {
    let text = match address {
        NetworkAddress::MachineName(name) => escaped(name),
        NetworkAddress::Uri(url) => escaped(url.as_str()),
        NetworkAddress::Ip(ip) => Cow::Owned(crate::escape::untrusted_owned(ip.to_string())),
    };
    SearchFact::new(SearchElement::AgentAddress, None, Some(text))
}

/// `value` as the record writes it.
fn escaped(value: &str) -> Cow<'_, str> {
    crate::escape::untrusted(value)
}
