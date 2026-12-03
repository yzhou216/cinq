// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Count of the messages that are on their way

use std::{
    sync::{Condvar, Mutex},
    time::Duration,
};

use crate::lock::lock;

/// Messages handed over and not yet sent or given up, which the interface
/// looks at and which dropping the network waits out
#[derive(Default)]
pub(super) struct Pending {
    count: Mutex<usize>,
    /// Told when the count reaches zero
    idle: Condvar,
}

impl Pending {
    pub(super) fn add(&self, messages: usize) {
        *lock(&self.count) += messages;
    }

    /// Takes `messages` off the count, as sent, given up, or never to arrive
    pub(super) fn done(&self, messages: usize) {
        let mut count = lock(&self.count);
        *count -= messages;
        if *count == 0 {
            self.idle.notify_all();
        }
    }

    pub(super) fn any(&self) -> bool {
        *lock(&self.count) > 0
    }

    /// Waits until nothing is pending, for `limit` at most
    pub(super) fn wait_idle(&self, limit: Duration) {
        drop(
            self.idle
                .wait_timeout_while(lock(&self.count), limit, |count| *count > 0)
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
    }
}
