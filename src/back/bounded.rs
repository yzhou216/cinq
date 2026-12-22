// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Questions to the file system that may never be answered
//!
//! A stat on a mount that has gone can wait without end, and neither Panic
//! nor the watch over the files may wait with it.  [`Claims::answered`] asks
//! on a thread of its own and waits for the answer a limited time, and a
//! question whose earlier ask has not answered is not asked again, so that
//! a hung mount costs one blocked thread and not one for each ask.
//! [`Claims::any`] asks the questions of a pass, such as the look at each
//! file of a show, in order on one helper thread, so that a pass costs one
//! thread and not one for each question.

mod pass;
#[cfg(test)]
mod tests;

use std::{
    collections::BTreeSet,
    sync::{Mutex, mpsc},
    thread,
    time::Duration,
};

use crate::lock::lock;

/// Keys of the questions that a thread is still asking
///
/// Kept in a static where used, since a hung mount belongs to the process
/// and outlives each watch and each failure that asks about it.
pub(super) struct Claims<K>(Mutex<BTreeSet<K>>);

impl<K> Claims<K> {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(BTreeSet::new()))
    }
}

impl<K: Ord + Clone + Send + 'static> Claims<K> {
    /// Returns what `ask` makes on a thread named `name`, or none when it
    /// has not answered after `wait`, and at once when the question of
    /// `key` is still being asked or no thread can start.  The thread ends
    /// when `ask` does.
    pub(super) fn answered<T: Send + 'static>(
        &'static self,
        key: K,
        wait: Duration,
        name: &str,
        ask: impl FnOnce() -> T + Send + 'static,
    ) -> Option<T> {
        let claim = Claim::of(self, key)?;
        let (sender, receiver) = mpsc::channel();
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                let answer = ask();
                // Given back first, so that the next ask finds it free as
                // soon as this one has its answer
                drop(claim);
                // Receiver has gone once the wait is over
                let _ = sender.send(answer);
            })
            .ok()?;
        receiver.recv_timeout(wait).ok()
    }
}

/// Right to ask one question, held by the thread that asks, and given back
/// when that thread ends, whether it panics or not
struct Claim<K: Ord + 'static>(&'static Claims<K>, K);

impl<K: Ord + Clone + 'static> Claim<K> {
    fn of(claims: &'static Claims<K>, key: K) -> Option<Self> {
        lock(&claims.0)
            .insert(key.clone())
            .then(|| Self(claims, key))
    }
}

impl<K: Ord + 'static> Drop for Claim<K> {
    fn drop(&mut self) {
        lock(&self.0.0).remove(&self.1);
    }
}
