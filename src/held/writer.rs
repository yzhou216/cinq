// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Thread that writes to standard error, so that a caller only queues its
//! bytes
//!
//! A write to standard error can wait without end, as it does while a
//! terminal is paused with Control+s or a pipe has a reader that stopped.
//! The interface must never wait on it, since GO and Panic must not, so the
//! bytes go through an unbounded channel to a thread that waits in its
//! place.  The channel keeps the order of the calls.

use std::{
    io::{self, Write},
    sync::mpsc::{self, Sender},
    thread,
    time::Duration,
};

enum Job {
    Bytes(Vec<u8>),
    /// Marker that the thread answers once it has written all before it
    Drained(Sender<()>),
}

pub(super) struct Writer {
    jobs: Sender<Job>,
}

impl Writer {
    pub(super) fn start(mut sink: impl Write + Send + 'static) -> io::Result<Self> {
        let (jobs, queue) = mpsc::channel();
        thread::Builder::new()
            .name("stderr".to_owned())
            .spawn(move || {
                queue.iter().for_each(|job| match job {
                    // Standard error may be closed, which is no failure
                    Job::Bytes(bytes) => drop(sink.write_all(&bytes)),
                    Job::Drained(done) => drop(done.send(())),
                });
            })?;
        Ok(Self { jobs })
    }

    /// Queues `bytes` after those queued before and returns at once.  A
    /// thread that panicked takes no more, and the bytes are lost with it,
    /// which leaves the caller as it was.
    pub(super) fn write(&self, bytes: Vec<u8>) {
        if !bytes.is_empty() {
            let _ = self.jobs.send(Job::Bytes(bytes));
        }
    }

    /// Waits until the thread has written what was queued before the call,
    /// but not longer than `patience`, since a standard error that never
    /// unblocks would keep the program from ending
    pub(super) fn drain(&self, patience: Duration) {
        let (done, drained) = mpsc::channel();
        if self.jobs.send(Job::Drained(done)).is_ok() {
            // A thread that ended drops the marker, which ends the wait too
            let _ = drained.recv_timeout(patience);
        }
    }
}
