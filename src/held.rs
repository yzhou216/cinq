// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Output kept back while the problems screen of `config.toml` shows
//!
//! The problems screen takes the alternate screen of a terminal, and what
//! reaches the terminal meanwhile is lost when it switches back.  From
//! [`hold`] to [`release`], what cinq writes with [`write()`] goes to a buffer
//! in memory instead.  On POSIX systems, so does what anything else writes
//! to standard output and error, such as the libraries for sound and
//! graphics, since [`hold`] points the descriptors at a pipe; on Windows,
//! only what [`write()`] takes is held.  [`release`] writes the buffer on the
//! main screen, once the problems clear or when the program ends.  The
//! buffer keeps the newest megabyte of output and [`release`] says how many
//! bytes before it were dropped.  The problems screen itself draws on
//! [`terminal`], which stays the real one meanwhile.
//!
//! No caller waits for standard error, which can block without end while a
//! terminal is paused or a pipe is full: [`write()`] and [`release`] queue
//! their bytes for a thread of its own, in the order of the calls, and
//! return at once.  A program that ends calls [`drain`], or holds a
//! [`Drain`], to let the thread write what is queued first.

mod buffer;
#[cfg(unix)]
mod redirect;
mod state;
#[cfg(test)]
mod tests;
mod writer;

#[cfg(unix)]
use std::{fs::File, os::fd::AsFd};
use std::{io, sync::OnceLock, time::Duration};

#[cfg(unix)]
use crate::lock::lock;
#[cfg(unix)]
use state::HELD;
#[cfg(test)]
use state::{Held, apply_to};
use state::{apply, writing};
use writer::Writer;

/// Longest wait for the thread of standard error to write what is queued,
/// since a standard error that never unblocks would otherwise keep the
/// program from ending
pub const PATIENCE: Duration = Duration::from_secs(2);

/// Writer of standard error, or nothing where its thread could not start
///
/// A static, since the process has one standard error and the order of what
/// reaches it is the order of the calls, from any thread.
static WRITER: OnceLock<Option<Writer>> = OnceLock::new();

/// Terminal on standard error, the real one while output is held
#[cfg(unix)]
type Terminal = File;

#[cfg(not(unix))]
type Terminal = io::Stderr;

/// Queues `bytes` for standard error, or holds them until [`release`] while
/// output is held
pub fn write(bytes: &[u8]) {
    apply(writing(bytes));
}

/// Holds output, from before the problems screen takes the terminal
pub fn hold() {
    // Lines queued before belong to the screen that shows now, and the
    // redirect would send them to the buffer.  The wait takes no lock, so
    // that no caller of [`write()`] waits for it.
    drain();
    apply(|held| (held.hold(), Vec::new()));
}

/// Queues the held output for standard error, once the main screen shows
/// again, and stops holding
pub fn release() {
    apply(state::Held::released);
}

/// Returns standard error as it was before [`hold`], for the problems screen
/// to draw on and to ask about the terminal
#[cfg(unix)]
pub fn terminal() -> io::Result<Terminal> {
    match &lock(&HELD).redirect {
        Some(redirect) => redirect.terminal(),
        None => io::stderr().as_fd().try_clone_to_owned().map(File::from),
    }
}

#[cfg(not(unix))]
pub fn terminal() -> io::Result<Terminal> {
    Ok(io::stderr())
}

/// Waits until what [`write()`] and [`release`] queued is written, but at
/// most [`PATIENCE`], for a program that is about to end
pub fn drain() {
    if let Some(writer) = WRITER.get().and_then(Option::as_ref) {
        writer.drain(PATIENCE);
    }
}

/// Drains when dropped, so that a program that ends by returning or by a
/// panic loses nothing queued
pub struct Drain;

impl Drop for Drain {
    fn drop(&mut self) {
        drain();
    }
}

/// Returns the writer of standard error, started with the first use, or
/// nothing where no thread could start, which drops what is written
fn writer() -> Option<&'static Writer> {
    WRITER
        .get_or_init(|| Writer::start(io::stderr()).ok())
        .as_ref()
}
