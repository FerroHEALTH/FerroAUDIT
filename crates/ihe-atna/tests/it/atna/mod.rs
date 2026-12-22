// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: MIT OR Apache-2.0

//! ATNA, ITI-20 Record Audit Event: the spool a sender stores into when it
//! cannot reach its repository (ITI TF-2 §3.20.4.1.1), and the forwarder
//! that delivers from it.

#[cfg(feature = "atna")]
mod closing;
#[cfg(feature = "atna")]
mod escaping;
#[cfg(any(feature = "atna", feature = "feed"))]
mod failure;
#[cfg(feature = "atna")]
mod forwarder;
#[cfg(feature = "atna")]
mod message;
#[cfg(feature = "atna")]
mod mutual;
#[cfg(any(feature = "atna", feature = "feed"))]
mod outbox;
#[cfg(feature = "atna")]
mod probe;
#[cfg(feature = "atna")]
pub(crate) mod repository;
mod spool;
#[cfg(feature = "atna")]
mod targets;

#[cfg(any(feature = "atna", feature = "feed"))]
use std::time::{Duration, Instant};

#[cfg(any(feature = "atna", feature = "feed"))]
use ihe_atna::atna::forwarder::{Forwarder, Status};
use secrecy::SecretSlice;

/// A synthetic message, `text` as bytes.
fn message(text: &str) -> SecretSlice<u8> {
    SecretSlice::from(text.as_bytes().to_vec())
}

/// Waits until `done` holds of the forwarder's status or `deadline` passes,
/// and returns the last status.
#[cfg(any(feature = "atna", feature = "feed"))]
pub(crate) async fn until(
    forwarder: &Forwarder,
    deadline: Instant,
    done: impl Fn(&Status) -> bool,
) -> Status {
    loop {
        let status = forwarder.status();
        if done(&status) || Instant::now() >= deadline {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
