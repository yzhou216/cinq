// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The thread under test, with the channels around it

use std::{
    io, iter,
    sync::mpsc,
    thread::{self, JoinHandle},
    time::Duration,
};

use futures::channel::mpsc::{self as reporting, UnboundedReceiver};

use crate::{
    back::light::{Interface, Universe, Universes, binding, sending::run},
    waiting::until,
};

/// The thread under test, with the channels around it
pub(super) struct Running {
    levels: mpsc::Sender<Universes>,
    reports: UnboundedReceiver<Option<String>>,
    thread: JoinHandle<()>,
}

impl Running {
    pub(super) fn start(
        list: impl Fn() -> io::Result<Vec<Interface>> + Send + 'static,
        refresh: Duration,
    ) -> Self {
        let (levels, received) = mpsc::channel();
        let (reporter, reports) = reporting::unbounded();
        Self {
            levels,
            reports,
            thread: thread::spawn(move || {
                run(
                    &received,
                    &reporter,
                    binding::open,
                    list,
                    binding::RETRY,
                    refresh,
                )
            }),
        }
    }

    pub(super) fn send(&self, universes: &[(u16, Universe)]) {
        self.levels
            .send(universes.iter().copied().collect())
            .expect("the thread is running");
    }

    /// Waits for the next report, which fails the test after the limit
    pub(super) fn report(&mut self) -> Option<String> {
        until("a report", || self.reports.try_recv().ok())
    }

    /// Drops the sender, waits for the thread to return, which fails the test
    /// after the limit, and returns the reports that it made at the end
    pub(super) fn ended(self) -> Vec<Option<String>> {
        drop(self.levels);
        until("the thread ending", || {
            self.thread.is_finished().then_some(())
        });
        self.thread.join().expect("the thread does not panic");
        let mut reports = self.reports;
        iter::from_fn(|| reports.try_recv().ok()).collect()
    }
}
