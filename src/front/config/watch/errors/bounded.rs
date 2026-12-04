// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Writing to the terminal for no longer than a wait
//!
//! A terminal that Control+s paused takes no byte until Control+q, so that
//! a write to it can wait without end.  The caller that holds the lock of
//! the problems screen, or that ends the program, cannot wait with it.

#[cfg(test)]
mod tests;

use std::{
    io::{self, Write},
    sync::mpsc,
    thread,
    time::Duration,
};

/// Writes `bytes` to the terminal that `open` returns, on a thread of its
/// own, and returns once they are written or `patience` has passed.  A
/// terminal that stays paused leaves that thread behind, which ends when the
/// terminal takes the bytes.
pub(super) fn write<W: Write>(
    open: impl FnOnce() -> io::Result<W> + Send + 'static,
    bytes: String,
    patience: Duration,
) {
    let (done, written) = mpsc::channel();
    let started = thread::Builder::new()
        .name("problems-screen".to_owned())
        .spawn(move || {
            // Sidebar lists the problems when the terminal cannot be written
            let _ = open().and_then(|mut terminal| terminal.write_all(bytes.as_bytes()));
            // Caller has stopped waiting when the receiver is gone
            let _ = done.send(());
        });
    if started.is_ok() {
        let _ = written.recv_timeout(patience);
    }
}
