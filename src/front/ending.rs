// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ending on a signal
//!
//! Control+c, a plain `kill`, and a closed terminal end the program as
//! closing the main window does, however it was started, from a terminal or
//! by a launcher: the problems screen switches back, the keeper of unsaved
//! changes makes the changes that wait, and standard error writes what is
//! queued, each for a few seconds at most.

#[cfg(all(test, unix))]
mod tests;

use std::process;

use super::{config, update::Settler};
use crate::held;

/// Makes the signals that end a program, SIGINT, SIGTERM, and SIGHUP on
/// POSIX systems, end cinq as described above, once `settler` is told which
/// keeper to wait for
pub fn handle(settler: Settler) {
    // Only a handler set before makes this fail, and none is
    let _ = ctrlc::set_handler(move || {
        config::restore();
        settler.settle();
        // Process::exit runs no destructors, and the problems left and the
        // lines of standard error are queued
        held::drain();
        // The status of a program that SIGINT ends, for each signal, since
        // the crate hands the handler no signal number to add to 128
        process::exit(130);
    });
}
