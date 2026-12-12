// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The IHE audit trail, one feature per layer:
//!
//! - `atna`: Audit Trail and Node Authentication, the sending half of ITI-20
//!   Record Audit Event (ITI TF-2 §3.20): the DICOM PS3.15 audit message over
//!   syslog with TLS, the store-and-forward spool and the forwarder.
//! - `balp`: the Basic Audit Log Patterns, the FHIR R4 `AuditEvent` an IHE
//!   FHIR transaction is audited as, sent over ITI-20's ATX: FHIR Feed
//!   through the same spool and forwarder.
//! - `retrieve`: Retrieve ATNA Audit Event (ITI-81), the query and its
//!   answer.
//! - `arr`: the Audit Record Repository, which receives ITI-20 over syslog
//!   and the FHIR Feed into the caller's store and answers ITI-81 over it.
//!
//! Module `user` names whom an audited exchange is made for, a user an OAuth
//! 2.0 access token names, a local user, or the system itself, and compiles
//! with or without a feature. Module `redact` is the `Debug` rendering of a
//! value that may name a patient or carry a credential, and `fhir_base` the
//! URL of an interaction under a FHIR base. Module `escape` (with `atna` or
//! `balp`) is the escape every value of a written record goes through, and
//! `retry_after` (feature `retry-after`, which `feed` enables) reads the wait
//! an HTTP answer's `Retry-After` field names, for any client.
//!
//! The syslog sender is shown in the docs of `atna::repository` and a BALP
//! record sent over the FHIR Feed in those of `atna::feed`, each a compiled
//! example.
//!
//! The profiles are published at <https://profiles.ihe.net/ITI/>. The crate
//! depends on no application: it is the audit transactions as Rust, for any
//! caller.
#![doc(test(attr(deny(warnings))))]

#[cfg(feature = "arr")]
pub mod arr;
#[cfg(any(feature = "atna", feature = "balp"))]
pub mod atna;
#[cfg(feature = "balp")]
pub mod balp;
#[cfg(all(feature = "recording", not(feature = "balp")))]
#[path = "balp/recording_only.rs"]
pub mod balp;
#[cfg(any(feature = "atna", feature = "balp"))]
pub mod escape;
#[cfg(any(feature = "atna", feature = "balp", feature = "redact"))]
pub mod fhir_base;
pub mod redact;
#[cfg(feature = "retrieve")]
pub mod retrieve;
#[cfg(feature = "retry-after")]
pub mod retry_after;
pub mod user;

// The Rust example of this crate's README compiles as a doctest, with the
// feature its syslog repository needs.
#[cfg(all(doctest, feature = "atna"))]
#[doc = include_str!("../README.md")]
struct CrateReadme;
