// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Subscriptions, which turn events into messages
//!
//! On Windows, the ticks of the clock wait for every window to draw, as
//! [`pace`] tells.

mod events;
mod pace;
#[cfg(test)]
mod tests;

use std::time::Duration;

use iced::{Size, Subscription, Task, event, keyboard, time, window};
use itertools::chain;

use super::keys;
use crate::{
    back::{Heard, TICK, osc_listen, watch},
    front::{App, Message, Report, config},
};
use events::{clicked, drawn, focused, in_main, side_pressed, wheeled};

/// Interval at which the files of the show are looked at, for a change
const RECHECK: Duration = Duration::from_secs(2);

/// How long the search line tells that no row matches
const NO_MATCH: Duration = Duration::from_secs(2);

/// Shortest wait for the next picture of a video cue, since a timer cannot
/// wait for no time at all
const SOONEST: Duration = Duration::from_millis(1);

/// Returns the wait for a picture that is due in `due` seconds, which is the
/// soonest wait when the time is negative, not a number, or too long to
/// count, since a timer must not take down the show
fn until(due: f64) -> Duration {
    Duration::try_from_secs_f64(due)
        .unwrap_or(SOONEST)
        .max(SOONEST)
}

/// Returns the message that tells what the OSC listener `heard`
fn told(heard: Heard) -> Message {
    match heard {
        Heard::Command(from, remote) => Message::Remote(from, remote),
        Heard::Ignored(line) => Message::Report(Report::OscIgnored(line)),
        Heard::Failed(problem) => Message::Report(Report::OscFailed(problem)),
        Heard::Listening => Message::Report(Report::OscListening),
    }
}

impl App {
    pub(super) fn subscription(&self) -> Subscription<Message> {
        let drawing = self.unmeasured().then(|| event::listen_with(drawn));
        let wheel = self.watching_wheel().then(|| in_main(self.main, wheeled));
        let settling = self
            .typing
            .search()
            .is_some_and(|search| search.warned)
            .then(|| time::every(NO_MATCH).map(|_| Message::Report(Report::SearchSettled)));
        let network = self
            .devices
            .checks()
            .map(|every| time::every(every).map(|_| Message::Report(Report::NetworkChecked)));
        Subscription::batch(chain!(
            Self::always(self.main),
            drawing,
            wheel,
            self.ticks(),
            self.rechecks(),
            settling,
            network,
            self.reconfigured(),
            self.listening()
        ))
    }

    /// Returns the subscriptions that run from start to end: the keys, the
    /// mouse, and the windows
    fn always(main: Option<window::Id>) -> [Subscription<Message>; 6] {
        [
            keyboard::listen().filter_map(keys::key_press),
            in_main(main, clicked),
            event::listen_with(side_pressed),
            event::listen_with(focused),
            window::resize_events()
                .map(|(window, size)| Message::Report(Report::Resized(window, size))),
            window::close_events().map(Message::Closed),
        ]
    }

    /// Returns the clock, which ticks when a cue runs or a picture is due
    fn ticks(&self) -> Option<Subscription<Message>> {
        let tick = self.running().then_some(TICK);
        let picture = self
            .stage
            .due()
            .filter(|_| self.stage.window().is_some() && self.moving_pictures())
            .map(until);
        chain!(tick, picture).min().map(|wait| {
            pace::after(self.last_tick, wait, self.paced_windows())
                .map(|at| Message::Report(Report::Tick(at)))
        })
    }

    /// Returns the watch over the files that cues have read, if any.  The
    /// files kept since the last message serve unless the show has changed
    /// them since, and another list of files starts another watch, so that
    /// a file read anew starts the next one.
    fn rechecks(&self) -> Option<Subscription<Message>> {
        Some(self.watched.clone().of(&self.workspace, self.show.id()))
            .filter(|watched| !watched.is_empty())
            .map(|watched| {
                Subscription::run_with(watched, |watched| watch(watched.files(), RECHECK))
                    .map(|()| Message::Report(Report::Recheck))
            })
    }

    /// Returns the watch over the file of the configuration, if it has one
    fn reconfigured(&self) -> Option<Subscription<Message>> {
        self.config.source.file().map(|file| {
            Subscription::run_with(
                (file.to_owned(), self.rewriter.clone()),
                |(file, rewriter)| {
                    config::watch(file.clone(), rewriter.clone(), config::Errors::standard())
                },
            )
            .map(|config| Message::Report(Report::Reconfigured(Box::new(config))))
        })
    }

    /// Returns the listener for incoming OSC, if the settings give an address
    fn listening(&self) -> Option<Subscription<Message>> {
        // Another address ends this subscription and starts the next, which
        // iced does by the changed data
        self.config.osc_listen.map(|address| {
            Subscription::run_with(address, |address| osc_listen(*address)).map(told)
        })
    }

    /// Returns the windows whose drawing the ticks of the clock wait for:
    /// on Windows, those that iced draws, and elsewhere none, since only
    /// winit's event loop on Windows lets one window keep another from
    /// drawing
    fn paced_windows(&self) -> Vec<window::Id> {
        if cfg!(windows) {
            self.drawn_windows()
        } else {
            Vec::new()
        }
    }

    pub(super) fn drawn_windows(&self) -> Vec<window::Id> {
        [self.main, self.stage.window()]
            .into_iter()
            .flatten()
            .filter(|window| !self.minimized.contains(window))
            .collect()
    }

    /// Returns the state once `window` has changed to `size`, which counts
    /// it as minimized while it has no size, as minimized windows have on
    /// Windows
    pub(super) fn resized(self, window: window::Id, size: Size) -> (Self, Task<Message>) {
        let app = self.with_minimized(window, size.width == 0.0 || size.height == 0.0);
        if app.main != Some(window) {
            return (app, Task::none());
        }
        // Rows of a half page that a count set, which Vim resets as the window
        // changes size, and the measures with them, which the task measures
        // anew so that the first page key finds one kept.  The labels of hint
        // mode would no longer lie on their places.
        let app = app.without_hints();
        Self {
            navigation: app.navigation.with_scroll(None),
            ..app
        }
        .with_window_height(size.height)
        .revealed()
    }

    pub(super) fn with_minimized(self, window: window::Id, minimized: bool) -> Self {
        let minimized = self
            .minimized
            .into_iter()
            .filter(|minimized| *minimized != window)
            .chain(minimized.then_some(window))
            .collect();
        Self { minimized, ..self }
    }
}
