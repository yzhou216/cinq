// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Order of the writes that threads make to config.toml

use std::{
    hash::{Hash, Hasher},
    path::Path,
    sync::{Arc, Mutex, MutexGuard},
};

use super::edit::keep_audio_device;
use crate::{back::Device, lock::lock};

/// What the threads that change config.toml share: the lock that each holds
/// while it reads the file to change it and writes it back, so that two
/// threads cannot each write over what the other changed, and the number of
/// the latest choice of an audio device that the file has taken.  The
/// interface owns one and hands clones to the threads, so that two
/// interfaces, as two tests are, never wait for one another.
#[derive(Debug, Clone, Default)]
pub struct Rewriter(Arc<Mutex<u64>>);

impl Rewriter {
    /// Holds the lock of the writes, with the number of the latest choice
    pub(super) fn holding(&self) -> MutexGuard<'_, u64> {
        lock(&self.0)
    }

    /// Keeps the audio device as `keep_audio_device` does, unless the file
    /// has taken a later choice already, so that the latest choice wins
    /// whichever thread reaches the file first.  The interface numbers the
    /// choices as it makes them, in order, and the threads that write them
    /// have no order.
    pub fn keep_latest_audio_device(
        &self,
        file: &Path,
        device: &Device,
        choice: u64,
    ) -> Result<(), String> {
        let mut latest = self.holding();
        if *latest > choice {
            return Ok(());
        }
        *latest = choice;
        keep_audio_device(file, device)
    }
}

/// A clone hashes as the rewriter it comes from, so that the subscription
/// that holds one keeps its identity from one update of the interface to the
/// next
impl Hash for Rewriter {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}
