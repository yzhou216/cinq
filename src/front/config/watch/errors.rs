// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the watch writes out the problems of each reading of the file
//!
//! On a terminal, the problems take a screen of their own while any are
//! left, the alternate screen that full-screen programs use.  Each reading
//! draws its problems there in place of those before, and the first reading
//! without any switches back to the screen as it was, prompt and all.
//! Problems left when the program ends come back to that screen once, so
//! that they stay in sight.  A file or a pipe takes the problems of each
//! reading in turn, as a log.  A thread of the watch's own writes them out,
//! in the order of the readings.  Whatever else is written to standard
//! output and error while the problems show, by cinq and by the libraries
//! it uses, waits in [`held`] for the main screen and comes out there once
//! the problems clear, or before those left at the end.  The problems
//! screen itself draws on the terminal that [`held`] keeps apart.

mod bounded;
mod look;
mod screen;
#[cfg(test)]
mod tests;

use std::{
    env,
    io::{self, IsTerminal, Write},
    panic, process,
    sync::{Mutex, TryLockError, mpsc},
    thread,
};

use crate::{front::config::Config, held, lock::lock};
use screen::{restored, screen, written};

/// Configuration whose problems the alternate screen of standard error
/// shows, while it does
static SHOWN: Mutex<Option<Config>> = Mutex::new(None);

pub enum Errors {
    /// Terminal on standard error
    Screen,
    /// File or pipe
    Log(Box<dyn Write + Send>),
}

impl Errors {
    pub fn standard() -> Self {
        if switchable() {
            look::install();
            Self::Screen
        } else {
            Self::Log(Box::new(io::stderr()))
        }
    }
}

/// Makes the program switch standard error back from the problems screen
/// however it ends: on a panic, on Control+c, and on the signals that end
/// a program
pub fn guard() {
    if !switchable() {
        return;
    }
    let hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        restored_on_panic(thread::current().name(), &SHOWN, restored);
        hook(info);
    }));
    // Only a handler set before makes this fail, and none is
    let _ = ctrlc::set_handler(|| {
        restore();
        // Process::exit runs no destructors, and the problems left are queued
        held::drain();
        process::exit(130);
    });
}

/// Switches back with `restore` from the problems screen that `shown` holds,
/// when the thread named `thread` panics
fn restored_on_panic(
    thread: Option<&str>,
    shown: &Mutex<Option<Config>>,
    restore: impl FnOnce(&mut Option<Config>),
) {
    // Panics on other threads, such as those that decode video, leave the
    // program running
    if thread == Some("main") {
        match shown.try_lock() {
            Ok(mut shown) => restore(&mut shown),
            Err(TryLockError::Poisoned(poisoned)) => restore(&mut poisoned.into_inner()),
            // Thread that panics while it holds the lock would wait for
            // itself
            Err(TryLockError::WouldBlock) => {}
        }
    }
}

/// Switches standard error back from the problems screen, if it shows, and
/// writes out the problems left once
pub fn restore() {
    restored(&mut lock(&SHOWN));
}

/// Starts the thread of a watch that writes out to `errors` the problems of
/// each configuration sent to it, in turn, and returns the way to it, whose
/// going ends the thread
pub(super) fn warner(errors: Errors) -> mpsc::Sender<Config> {
    let (sender, configs) = mpsc::channel();
    thread::spawn(move || match errors {
        Errors::Screen => screen(&configs),
        // Sidebar lists the problems even when standard error is gone
        Errors::Log(mut target) => configs.iter().for_each(|config| {
            let _ = target.write_all(written(&config).as_bytes());
        }),
    });
    sender
}

/// Returns whether standard error is a terminal that can switch screens,
/// which one that calls itself dumb cannot
fn switchable() -> bool {
    // Windows consoles set no TERM, but take escape sequences once asked
    let escapes = anstyle_query::windows::enable_ansi_colors() == Some(true)
        || env::var_os("TERM").is_some_and(|term| term != "dumb");
    held::terminal().is_ok_and(|terminal| terminal.is_terminal()) && escapes
}
