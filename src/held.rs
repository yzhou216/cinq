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
#[cfg(test)]
mod tests;
mod writer;

#[cfg(unix)]
use std::{fs::File, os::fd::AsFd};
use std::{
    io, mem,
    sync::{Mutex, OnceLock},
    time::Duration,
};

use crate::lock::lock;
use buffer::Buffer;
#[cfg(unix)]
use redirect::Redirect;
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

/// Whether standard error is held, and the redirect that holds it
///
/// A static for the same reason as [`WRITER`]: the descriptors that the
/// redirect moves belong to the process.
static HELD: Mutex<Held> = Mutex::new(Held {
    holding: false,
    #[cfg(unix)]
    redirect: None,
});

/// Bytes that wait for the main screen, which the thread of the redirect
/// fills too and so cannot sit with the state of [`HELD`]
static BUFFER: Mutex<Buffer> = Mutex::new(Buffer::new());

#[derive(Default)]
struct Held {
    holding: bool,
    /// Descriptors that point at the buffer, when they could
    #[cfg(unix)]
    redirect: Option<Redirect>,
}

impl Held {
    fn hold(self) -> Self {
        if self.holding {
            return self;
        }
        Self {
            holding: true,
            #[cfg(unix)]
            redirect: Redirect::start(retain).ok(),
        }
    }

    /// Returns the state once the main screen shows again, and the bytes
    /// that waited for it
    fn released(self) -> (Self, Vec<u8>) {
        #[cfg(unix)]
        if let Some(redirect) = self.redirect {
            redirect.stop();
        }
        (Self::default(), mem::take(&mut *lock(&BUFFER)).written())
    }
}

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
    apply(Held::released);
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

/// Steps the state and queues what the step returns while the lock is held,
/// so that no line comes between a switch of screens and the hold or release
/// that goes with it
fn apply(step: impl FnOnce(Held) -> (Held, Vec<u8>)) {
    apply_to(&HELD, writer(), step);
}

fn apply_to(
    state: &Mutex<Held>,
    writer: Option<&Writer>,
    step: impl FnOnce(Held) -> (Held, Vec<u8>),
) {
    let mut held = lock(state);
    let (next, bytes) = step(mem::take(&mut *held));
    *held = next;
    if let Some(writer) = writer {
        writer.write(bytes);
    }
}

/// Returns the step that holds `bytes`, or writes them when output is not
/// held
fn writing(bytes: &[u8]) -> impl FnOnce(Held) -> (Held, Vec<u8>) {
    move |held| {
        if held.holding {
            retain(bytes);
            (held, Vec::new())
        } else {
            (held, bytes.to_vec())
        }
    }
}

/// Returns the writer of standard error, started with the first use, or
/// nothing where no thread could start, which drops what is written
fn writer() -> Option<&'static Writer> {
    WRITER
        .get_or_init(|| Writer::start(io::stderr()).ok())
        .as_ref()
}

fn retain(bytes: &[u8]) {
    let mut buffer = lock(&BUFFER);
    *buffer = mem::take(&mut *buffer).pushed(bytes);
}
