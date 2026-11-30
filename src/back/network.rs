// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Network output, where the back end has side effects
//!
//! [`Network::send`] hands the messages of network cues to a thread of its
//! own, which passes each to a worker thread of its destination.  A worker
//! sends its messages in order over a TCP connection that lasts through a
//! burst, as [`connection`] tells, or as one UDP datagram each to the
//! address that the host name resolved to at the start of the burst.
//! Messages to different destinations therefore do not wait for each other,
//! and the host name of a destination is resolved on its own worker.
//!
//! A message that cannot go out within [`Patience::late`] of being handed
//! over, as one behind a console that does not answer, is dropped rather
//! than sent late, since a console cue that fires late does more harm than
//! one that does not fire.  Dropping the network waits for the messages on
//! their way, so that a cue fired as the window closes still goes out.  Why
//! a message to a destination last failed stays for the interface to show
//! until a message gets there or no cue names the destination any more, and
//! warns once on standard error.

mod address;
mod connection;
mod dispatch;
mod patience;
#[cfg(test)]
mod tests;
mod worker;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use super::osc::Outgoing;
use crate::lock::lock;
use dispatch::dispatch;
use patience::Patience;

const CHECK: Duration = Duration::from_millis(100);

#[derive(Default)]
struct Shared {
    /// Why the last message to each destination failed, in the words of
    /// [`crate::warn::words`], until one gets there
    problems: Mutex<BTreeMap<String, String>>,
    pending: AtomicUsize,
}

pub struct Network {
    sender: mpsc::Sender<Vec<(Instant, Outgoing)>>,
    shared: Arc<Shared>,
    patience: Patience,
}

impl Network {
    pub fn open() -> Self {
        Self::with_patience(Patience::STANDARD)
    }

    /// Opens a network with limits of its own, which tests widen
    fn with_patience(patience: Patience) -> Self {
        let (sender, messages) = mpsc::channel();
        let shared = Arc::<Shared>::default();
        let sending = Arc::clone(&shared);
        thread::spawn(move || dispatch(&messages, &sending, patience));
        Self {
            sender,
            shared,
            patience,
        }
    }

    pub fn send(&self, messages: Vec<Outgoing>) {
        self.send_since(messages, Instant::now());
    }

    /// Hands over `messages` as though at `handed`, for tests of lateness
    fn send_since(&self, messages: Vec<Outgoing>, handed: Instant) {
        if !messages.is_empty() {
            self.shared
                .pending
                .fetch_add(messages.len(), Ordering::Relaxed);
            let stamped = messages
                .into_iter()
                .map(|message| (handed, message))
                .collect();
            // Fails only once the thread has gone, which only a panic outside
            // the handling of a message causes, and then no worker will take
            // the count back
            if let Err(gone) = self.sender.send(stamped) {
                self.shared
                    .pending
                    .fetch_sub(gone.0.len(), Ordering::Relaxed);
            }
        }
    }

    /// Returns why messages to the `named` destinations last failed, as
    /// `message not sent: connection refused`, each with the value that
    /// `named` holds for its destination, such as the cue that names it, whose
    /// inspector shows the destination.  A destination that no cue names any
    /// more is forgotten, since fixing a typo in a cue would otherwise leave
    /// the warning of the old one.
    pub fn problems<T: Copy>(&self, named: &BTreeMap<String, T>) -> Vec<(T, String)> {
        let mut problems = lock(&self.shared.problems);
        problems.retain(|destination, _| named.contains_key(destination));
        problems
            .iter()
            .filter_map(|(destination, reason)| {
                named
                    .get(destination)
                    .map(|&named| (named, format!("message not sent: {reason}")))
            })
            .collect()
    }

    /// Returns the `named` destinations that messages last failed to reach,
    /// so that each cue that names one can tell so on its own row
    pub fn failed<T>(&self, named: &BTreeMap<String, T>) -> BTreeSet<String> {
        lock(&self.shared.problems)
            .keys()
            .filter(|destination| named.contains_key(*destination))
            .cloned()
            .collect()
    }

    /// Returns how often the interface should look again while messages are
    /// on their way, since they can change the problems
    pub fn checks(&self) -> Option<Duration> {
        (self.shared.pending.load(Ordering::Relaxed) > 0).then_some(CHECK)
    }
}

impl Drop for Network {
    /// Waits for the messages that are on their way, for [`Patience::late`] at
    /// most, which is as long as any of them may take, so that a network cue
    /// fired just before the window closes still goes out
    fn drop(&mut self) {
        let end = Instant::now() + self.patience.late;
        while self.shared.pending.load(Ordering::Relaxed) > 0 && Instant::now() < end {
            thread::sleep(Duration::from_millis(5));
        }
    }
}
