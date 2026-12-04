// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Waiting for the thread of the keeper to make the changes sent to it

use std::{
    sync::{Arc, Mutex, Weak, mpsc},
    time::Duration,
};

use super::{Job, Keeper};
use crate::lock::lock;

/// Longest that closing the window waits for the thread of the keeper
const CLOSING: Duration = Duration::from_secs(5);

/// Way from the handler of a signal to the thread of the keeper, which both
/// share since the keeper comes later than the handler.  It holds no way
/// open, so that the thread of the keeper still ends when the keeper and its
/// readers go.
#[derive(Clone, Default)]
pub struct Settler(Arc<Mutex<Weak<mpsc::Sender<Job>>>>);

impl Settler {
    /// Takes `keeper` as the one that [`Self::settle`] waits for
    pub fn watch(&self, keeper: &Keeper) {
        *lock(&self.0) = Arc::downgrade(&keeper.jobs);
    }

    /// Waits for the thread of the keeper to make every change sent to it so
    /// far, for [`CLOSING`] at most, so that a signal that ends the program
    /// loses none
    pub fn settle(&self) {
        let settling = lock(&self.0).upgrade().map(|jobs| settling(&jobs));
        if let Some(settled) = settling {
            // Closing goes on whether the thread answered, took too long, or
            // has ended, which leaves nothing to wait for
            let _ = settled.recv_timeout(CLOSING);
        }
    }
}

/// Has the thread behind `jobs` run `then` once it has made every change
/// sent before
pub(super) fn after(jobs: &mpsc::Sender<Job>, then: impl FnOnce() + Send + 'static) {
    // A thread that has ended has no change left to make, so `then` never
    // runs, and whoever waits for it finds the way closed
    let _ = jobs.send(Job::After(Box::new(then)));
}

/// Returns the receiver that hears once the thread behind `jobs` has made
/// every change sent so far
pub(super) fn settling(jobs: &mpsc::Sender<Job>) -> mpsc::Receiver<()> {
    let (done, settled) = mpsc::channel();
    after(jobs, move || {
        // Waiter that gave up has dropped the receiver
        let _ = done.send(());
    });
    settled
}

impl Keeper {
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
