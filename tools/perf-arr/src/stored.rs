// SPDX-FileCopyrightText: Cadasto B.V.
// SPDX-License-Identifier: BUSL-1.1

//! A spool a previous process left full, which `POST /spool/open` opens
//! again: the restart of a sender whose repository was away. The open reads
//! each sealed segment through its index (#264), so its time is the index
//! reads and the depth they rebuild, never the messages.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use ihe_atna::atna::spool::{Spool, SpoolError};
use secrecy::SecretSlice;

use crate::BOUNDS;

/// The messages the spool holds: sixteen sealed segments of 4096.
pub(crate) const MESSAGES: usize = 1 << 16;

/// The tasks that fill it, each pushing [`SHARE`] in turn, so the writer
/// batches their flushes.
const FILLERS: usize = 64;

/// The messages each filling task pushes.
const SHARE: usize = 1 << 10;

const _: () = assert!(FILLERS * SHARE == MESSAGES, "the fillers fill the spool");

/// The stored spool's directory, opened by one request at a time.
#[derive(Debug)]
pub(crate) struct Stored {
    directory: PathBuf,
    opening: Mutex<()>,
}

/// Why the spool could not be filled.
#[derive(Debug, thiserror::Error)]
pub(crate) enum FillError {
    /// The spool did not open or refused a message.
    #[error("the stored spool could not be filled")]
    Spool(#[from] SpoolError),
    /// A filling task panicked or was cancelled.
    #[error("a task filling the stored spool ended early")]
    Task(#[from] tokio::task::JoinError),
    /// The spool opened again with another depth than it was filled with.
    #[error("the stored spool opened with {found} messages, not {MESSAGES}")]
    Depth {
        /// The depth it opened with.
        found: usize,
    },
}

impl Stored {
    /// Fills the spool in `directory` with [`MESSAGES`] synthetic syslog
    /// frames, closes it, and opens it once so its active segment is sealed
    /// with its index, as every later open finds it.
    ///
    /// # Errors
    ///
    /// A [`FillError`] when a message is not stored or the spool opens with
    /// another depth.
    pub(crate) async fn filled(directory: &Path) -> Result<Self, FillError> {
        let spool = Arc::new(Spool::open(directory, BOUNDS)?);
        let mut fillers = Vec::with_capacity(FILLERS);
        for filler in 0..FILLERS {
            let spool = Arc::clone(&spool);
            fillers.push(tokio::spawn(async move {
                for index in 0..SHARE {
                    let text = format!("<AuditMessage>Qz7-{filler:02}-{index:04}</AuditMessage>");
                    let frame = SecretSlice::from(format!("{} {text}", text.len()).into_bytes());
                    match spool.push(frame).await {
                        // NOTE: a late write goes on and stores the message, which the
                        // depth check after the reopen counts.
                        Ok(()) | Err(SpoolError::Late { .. }) => {}
                        Err(error) => return Err(error),
                    }
                }
                Ok(())
            }));
        }
        for filler in fillers {
            filler.await??;
        }
        drop(spool);
        let stored = Self {
            directory: directory.to_owned(),
            opening: Mutex::new(()),
        };
        stored.open()?;
        Ok(stored)
    }

    /// Opens the spool and closes it again, one open at a time.
    ///
    /// # Errors
    ///
    /// A [`FillError`] when the spool does not open or opens with another
    /// depth than [`MESSAGES`].
    pub(crate) fn open(&self) -> Result<(), FillError> {
        let _one_at_a_time = self.opening.lock().unwrap_or_else(PoisonError::into_inner);
        let spool = Spool::open(&self.directory, BOUNDS)?;
        let found = spool.depth().messages;
        if found == MESSAGES {
            Ok(())
        } else {
            Err(FillError::Depth { found })
        }
    }
}
