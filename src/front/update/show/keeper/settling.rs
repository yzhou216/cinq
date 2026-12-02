// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Waiting for the thread of the keeper to make the changes sent to it

use std::{
    sync::{Arc, Mutex, Weak, mpsc},
    time::{Duration, Instant},
};

use super::{Job, Keeper};
use crate::lock::lock;

/// Longest that closing the window waits for the thread of the keeper
const CLOSING: Duration = Duration::from_secs(5);

/// Ways to the threads of the keepers that live, for a signal to settle.
/// They hold no way open, so that the thread of a keeper still ends when the
/// keeper and its readers go.
static LIVING: Mutex<Vec<Weak<mpsc::Sender<Job>>>> = Mutex::new(Vec::new());

/// Notes the way to the thread of a new keeper
pub(super) fn living(jobs: &Arc<mpsc::Sender<Job>>) {
    let mut living = lock(&LIVING);
    living.retain(|jobs| jobs.strong_count() > 0);
    living.push(Arc::downgrade(jobs));
}

/// Waits for the threads of all the keepers that live to make every change
/// sent to them so far, for [`CLOSING`] at most, so that a signal that ends
/// the program loses none
pub fn settle_all() {
    let deadline = Instant::now() + CLOSING;
    let settling: Vec<_> = lock(&LIVING)
        .iter()
        .filter_map(Weak::upgrade)
        .map(|jobs| settling(&jobs))
        .collect();
    settling.iter().for_each(|settled| {
        let _ = settled.recv_timeout(deadline.saturating_duration_since(Instant::now()));
    });
}

/// Has the thread behind `jobs` run `then` once it has made every change
/// sent before
fn after(jobs: &mpsc::Sender<Job>, then: impl FnOnce() + Send + 'static) {
    let _ = jobs.send(Job::After(Box::new(then)));
}

/// Returns the receiver that hears once the thread behind `jobs` has made
/// every change sent so far
fn settling(jobs: &mpsc::Sender<Job>) -> mpsc::Receiver<()> {
    let (done, settled) = mpsc::channel();
    after(jobs, move || {
        let _ = done.send(());
    });
    settled
}

impl Keeper {
    /// Has the thread run `then` once it has made every change sent before,
    /// which only the tests need
    #[cfg(test)]
    pub(in crate::front::update::show) fn after(&self, then: impl FnOnce() + Send + 'static) {
        after(&self.jobs, then);
    }

    /// Waits for the thread to make every change sent to it so far, which only
    /// the tests need, since closing the window must not wait without end
    #[cfg(test)]
    pub(in crate::front::update::show) fn settled(&self) {
        let _ = settling(&self.jobs).recv();
    }

    /// Waits for the thread to make every change sent to it so far, for
    /// `limit` at most, and returns whether it did
    pub(in crate::front::update::show) fn settled_within(&self, limit: Duration) -> bool {
        settling(&self.jobs).recv_timeout(limit).is_ok()
    }
}

impl Drop for Keeper {
    /// Waits for the thread to make every change sent to it, so that
    /// closing the window loses none, for [`CLOSING`] at most, since a disk
    /// that hangs must not keep the process alive after its window has gone
    fn drop(&mut self) {
        self.settled_within(CLOSING);
    }
}
