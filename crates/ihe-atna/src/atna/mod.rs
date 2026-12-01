// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: BUSL-1.1

//! ATNA, the audit trail of a Secure Node or Secure Application: ITI-20
//! Record Audit Event (ITI TF-2 §3.20).
//!
//! - `message` (feature `atna`): the DICOM PS3.15 Annex A.5 `AuditMessage`
//!   an event is recorded as, and `codes` the code tables it is written with.
//! - [`syslog`]: the RFC 5424 syslog message that carries it, with the PRI and
//!   MSGID §3.20.4.1.2 fixes, and its RFC 5425 octet-counted frame.
//! - `repository` (feature `atna`): the connection to an Audit Record
//!   Repository, TLS (RFC 5425) unless a development caller asks otherwise.
//! - [`spool`]: the bounded local store ITI-20 requires of a sender that
//!   cannot reach its repository (§3.20.4.1.1): one file per message on disk,
//!   fsynced before it counts as stored, or a queue in memory for
//!   development.
//! - `feed` (feature `feed`): the ATX: FHIR Feed Option's Send Audit
//!   Resource Request, a FHIR `create` of one `AuditEvent` (the `RESTful` ATNA
//!   supplement, ITI TF-2 §3.20.4.2), sent through the caller's client.
//! - `forwarder` (feature `atna` or `feed`): the sender that writes every
//!   message to the spool, or a caller's own store, first and delivers it
//!   from there, in order.
//! - `retry` (feature `atna` or `feed`): the rounds the forwarder retries a
//!   failed delivery in.
//!
//! The spool and the syslog frame compile under either `atna` or `balp`; the
//! forwarder under a feature that gives it a destination; the syslog
//! sender's message and TLS connection under `atna` alone; and the FHIR Feed
//! under `feed`, which adds `balp`.
//!
//! A message names whatever its event names, a patient identifier included,
//! so no part of this module logs a message or renders one in `Debug`.

#[cfg(feature = "atna")]
pub mod codes;
#[cfg(feature = "feed")]
pub mod feed;
#[cfg(any(feature = "atna", feature = "feed"))]
pub mod forwarder;
#[cfg(feature = "atna")]
pub mod message;
#[cfg(feature = "atna")]
pub mod repository;
#[cfg(any(feature = "atna", feature = "feed"))]
pub mod retry;
#[cfg(feature = "feed")]
mod retry_after;
pub mod spool;
pub mod syslog;

/// The `tracing` targets the spool and the forwarder log under: an interface
/// an operator's log filter names, so they never follow the module layout.
///
/// Every event of the spool, its reservations and its in-flight writes names
/// [`SPOOL`](targets::SPOOL); every event of the forwarder, a failure to reach
/// a syslog repository or a FHIR Feed repository included, names
/// [`FORWARDER`](targets::FORWARDER). The
/// repository connection and the FHIR Feed client log nothing of their own:
/// they return their failures to the forwarder, which logs them. No
/// specification governs the names: our own design.
pub mod targets {
    /// The target of every event of the spool.
    pub const SPOOL: &str = "ihe_atna::atna::spool";
    /// The target of every event of the forwarder.
    pub const FORWARDER: &str = "ihe_atna::atna::forwarder";
    /// The target of every event of the Audit Record Repository (feature
    /// `arr`).
    #[cfg(feature = "arr")]
    pub const REPOSITORY: &str = "ihe_atna::arr";
}

/// `error` with its causes, joined, for a log line.
pub(crate) fn chain(error: &dyn std::error::Error) -> String {
    let mut line = error.to_string();
    let mut cause = error.source();
    while let Some(source) = cause {
        line.push_str(": ");
        line.push_str(&source.to_string());
        cause = source.source();
    }
    line
}
