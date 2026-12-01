// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing the problems on the alternate screen, and switching back from it

use std::{
    io::{self, Write},
    iter,
    sync::mpsc::{self, RecvTimeoutError},
    time::Duration,
};

use terminal_size::terminal_size_of;

use super::{SHOWN, bounded};
use crate::{front::config::Config, held, lock::lock};

/// Escape sequence that switches a terminal to its alternate screen
pub(super) const ENTER: &str = "\x1b[?1049h";

/// Escape sequence that switches a terminal back to its main screen
pub(super) const LEAVE: &str = "\x1b[?1049l";

/// Escape sequence that homes the cursor and erases the screen
pub(super) const CLEAR: &str = "\x1b[H\x1b[2J";

/// Time between looks at the size of the terminal while the problems show
const RESIZE: Duration = Duration::from_millis(250);

/// Draws the problems of each configuration from `configs` on the problems
/// screen of standard error, and draws them again when the terminal changes
/// size while they show
pub(super) fn screen(configs: &mpsc::Receiver<Config>) {
    let size = || {
        held::terminal()
            .ok()
            .and_then(|terminal| terminal_size_of(&terminal))
    };
    // Readings, and while the problems show, a pause now and then without one
    let readings = iter::from_fn(|| {
        let reading = if lock(&SHOWN).is_some() {
            configs.recv_timeout(RESIZE)
        } else {
            configs.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match reading {
            Err(RecvTimeoutError::Disconnected) => None,
            reading => Some(reading.ok()),
        }
    });
    readings.fold(size(), |seen, reading| {
        let now = size();
        let mut shown = lock(&SHOWN);
        let resized = shown.as_ref().filter(|_| now != seen).cloned();
        if let Some(config) = reading.or(resized) {
            redrawn(&mut shown, config);
        }
        now
    });
}

/// Draws the problems of `config` on the terminal in place of those that
/// `shown` holds, and holds the output of the program while any are left
fn redrawn(shown: &mut Option<Config>, config: Config) {
    let problems = !config.problems.is_empty();
    if problems {
        held::hold();
    }
    drawn_on(held::terminal, shown, config);
    if !problems {
        held::release();
    }
}

/// Writes the switch from the screen that `shown` holds to the problems of
/// `config` to the terminal that `open` returns, and keeps `config` as shown
/// while any of its problems are left
pub(super) fn drawn_on<W: Write>(
    open: impl FnOnce() -> io::Result<W> + Send + 'static,
    shown: &mut Option<Config>,
    config: Config,
) {
    // The lock stays while the bytes go out, so that a restore cannot come
    // between them, and the wait is bounded, so that it cannot hold it long
    bounded::write(open, switched(shown.is_some(), &config), held::PATIENCE);
    *shown = (!config.problems.is_empty()).then_some(config);
}

/// Returns what takes a terminal from the problems screen, when it is
/// `showing`, or from its main screen, to the problems of `config`: their
/// own screen while there are any, and the main screen once there are none
pub(super) fn switched(showing: bool, config: &Config) -> String {
    let drawn = written(config);
    match (showing, drawn.is_empty()) {
        (false, true) => String::new(),
        (true, true) => LEAVE.to_owned(),
        (false, false) => format!("{ENTER}{CLEAR}{drawn}"),
        (true, false) => format!("{CLEAR}{drawn}"),
    }
}

/// Returns the problems of `config` as miette draws them
pub(super) fn written(config: &Config) -> String {
    config
        .reports()
        .map(|report| format!("{report:?}\n"))
        .collect()
}

/// Switches the terminal back from the problems screen that shows those of
/// `config`, then writes what was held meanwhile on the main screen, and
/// last the problems, so that they stay in sight
pub(super) fn restored(shown: &mut Option<Config>) {
    if let Some(config) = restored_on(held::terminal, shown) {
        held::release();
        held::write(written(&config).as_bytes());
    }
}

/// Switches the terminal that `open` returns back from the problems screen,
/// if `shown` holds any problems, and returns those problems
pub(super) fn restored_on<W: Write>(
    open: impl FnOnce() -> io::Result<W> + Send + 'static,
    shown: &mut Option<Config>,
) -> Option<Config> {
    shown
        .take()
        .inspect(|_| bounded::write(open, LEAVE.to_owned(), held::PATIENCE))
}
