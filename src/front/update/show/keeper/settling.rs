// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Waiting for the thread of the keeper to make the changes sent to it

use std::{sync::mpsc, time::Duration};

use super::{Job, Keeper};

/// Longest that closing the window waits for the thread of the keeper
const CLOSING: Duration = Duration::from_secs(5);

impl Keeper {
    /// Has the thread run `then` once it has made every change sent before
    pub(in crate::front::update::show) fn after(&self, then: impl FnOnce() + Send + 'static) {
        let _ = self.jobs.send(Job::After(Box::new(then)));
    }

    /// Waits for the thread to make every change sent to it so far, which only
    /// the tests need, since closing the window must not wait without end
    #[cfg(test)]
    pub(in crate::front::update::show) fn settled(&self) {
        let _ = self.settling().recv();
    }

    /// Waits for the thread to make every change sent to it so far, for
    /// `limit` at most, and returns whether it did
    pub(in crate::front::update::show) fn settled_within(&self, limit: Duration) -> bool {
        self.settling().recv_timeout(limit).is_ok()
    }

    /// Returns the receiver that hears once the thread has made every change
    /// sent so far
    fn settling(&self) -> mpsc::Receiver<()> {
        let (done, settled) = mpsc::channel();
        self.after(move || {
            let _ = done.send(());
        });
        settled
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
