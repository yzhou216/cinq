// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reports of what happened without the operator: the clock, the windows,
//! the threads of work, and the watch on the configuration file

use iced::Task;

use super::{super::Measured, App, Message, Report};

impl App {
    pub(super) fn reported_by(self, message: Message) -> (Self, Task<Message>) {
        match message {
            Message::Report(report) => self.reported(report),
            message => (self.settled_by(message), Task::none()),
        }
    }

    /// Applies a report by the arm of its kind.  The match names every kind
    /// of report, with no arm for the rest, so that a new report has no
    /// place to go until it is applied, and an arm whose guard does not
    /// hold is followed by one that leaves the state as it is.
    fn reported(self, report: Report) -> (Self, Task<Message>) {
        let app = match report {
            Report::Tick(now) => self.ticked(now),
            Report::Landed { from, row } if self.spot() == from => {
                self.at_row(row.saturating_add(1))
            }
            // Place that the key of the page found has changed since
            Report::Landed { .. } => self,
            Report::Measured(Measured::Rows {
                serial,
                rows,
                count,
                shape,
            }) => self.with_measure(serial, rows, count, shape),
            Report::Measured(Measured::Help(view)) => self.with_help_measure(view),
            Report::Drawn(window) if self.main == Some(window) && self.unmeasured() => {
                let measure = self.measure_rows();
                return (self, measure);
            }
            // Another window drew, or the rows have a measure already
            Report::Drawn(_) => self,
            Report::Reached { from, row } if self.spot() == from => {
                self.jumping(|app| app.at_row(row.saturating_add(1)))
            }
            // Place that the key of the jump found has changed since
            Report::Reached { .. } => self,
            Report::SearchSettled => self.search_settled(),
            Report::Hinted(places) => self.hinted(places),
            Report::Loaded(show, found) => self.loaded(show, found),
            Report::Recheck => return self.recheck(),
            // News of the network output and of the light thread, which
            // Cinq takes up around the update
            Report::NetworkChecked | Report::LightTold(_) => self,
            Report::OscIgnored(line) => self.with_ignored(line),
            Report::OscFailed(problem) => Self {
                problems: self.problems.with_osc(Some(problem)),
                ..self
            },
            Report::OscListening => Self {
                problems: self.problems.with_osc(None),
                ..self
            },
            Report::Rechecked(show, found) => self.rechecked(show, found),
            // Keys typed halfway went by the bindings before, so the update
            // drops them, as it does for most messages
            Report::Reconfigured(config) => Self {
                problems: self
                    .problems
                    .with_osc_setting(config.osc_listen == self.config.osc_listen),
                config: *config,
                ..self
            },
            Report::LinkOpened(result) => Self {
                problems: self.problems.with_link(result.err()),
                ..self
            },
            Report::AudioDevicesListed(serial, listed) => self.with_audio_devices(serial, listed),
            Report::AudioDeviceKept(kept) => Self {
                problems: self.problems.with_device(kept.err()),
                ..self
            },
            Report::Saved(saved) => self.saved(saved),
            Report::Resized(window, size) => return self.resized(window, size),
            // Stage window holds no cue list to keep in view, nor places that
            // hint mode could label out of its sight
            Report::WindowFocused(window) => {
                let app = if self.stage.is_window(window) {
                    self.without_hints()
                } else {
                    self
                };
                Self {
                    stage: app.stage.with_keyboard_in(window),
                    ..app
                }
            }
            Report::Held(held) => Self {
                typing: self
                    .typing
                    .with_keyboard_changed(|keyboard| keyboard.with_held(held)),
                ..self
            },
        };
        (app, Task::none())
    }
}
