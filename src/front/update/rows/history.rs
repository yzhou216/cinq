// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The places that jumps have left, which going back and forward walk along, as
//! the jump list of Vim does
//!
//! A place is a cue list with a selected cue, or a cue list with none, or the
//! outputs with a selected output, or with none.  The history lives in the
//! interface state only, so that neither the show file nor undo ever holds
//! it.  A jump after going back moves the places ahead behind, in the order
//! of the list of Vim, so that none is lost.

mod places;

use iced::Task;

use crate::front::{App, Message, Spot, update::focus::unfocus};
pub(in crate::front) use places::History;
use places::alive;

impl App {
    pub(in crate::front::update) fn spot(&self) -> Spot {
        if self.navigation.outputs_shown() {
            self.navigation.output().map_or(Spot::Outputs, Spot::Output)
        } else {
            self.selected_here()
                .map_or(Spot::List(self.navigation.list()), Spot::Cue)
        }
    }

    fn at(self, spot: Spot) -> Self {
        match spot {
            Spot::Cue(id) => self.showing_cues().with_selection(id),
            Spot::List(list) => {
                let app = self.showing_cues();
                Self {
                    navigation: app.navigation.in_list(list, None),
                    ..app
                }
            }
            Spot::Output(output) => Self {
                navigation: self.navigation.with_output(Some(output)),
                ..self
            }
            .showing_outputs(),
            Spot::Outputs => self.showing_outputs(),
        }
    }

    /// Runs `go`, a command that moves to another place by what it is, and
    /// remembers the place that it left unless it stayed.  The place is read
    /// before `go` runs, so that a `go` which shows the cue list in place of
    /// the outputs still remembers where it came from.
    pub(in crate::front::update) fn jumping(self, go: impl FnOnce(Self) -> Self) -> Self {
        let from = self.spot();
        go(self).jumped_from(from)
    }

    /// Remembers `from` as the place that a jump left, unless the jump
    /// stayed there
    pub(in crate::front::update) fn jumped_from(self, from: Spot) -> Self {
        if self.spot() == from {
            self
        } else {
            Self {
                history: self.history.jumped(from),
                ..self
            }
        }
    }

    /// Runs `go` as [`App::jumping`] does, but remembers the place only when
    /// the view changed, to another cue list or to the cue list in place of
    /// the outputs, since a click on a cue of the list on screen points at
    /// what is in view
    pub(super) fn crossing(self, go: impl FnOnce(Self) -> Self) -> Self {
        let (from, view) = (
            self.spot(),
            (self.navigation.outputs_shown(), self.navigation.list()),
        );
        let app = go(self);
        if (app.navigation.outputs_shown(), app.navigation.list()) == view {
            app
        } else {
            Self {
                history: app.history.jumped(from),
                ..app
            }
        }
    }

    /// Runs `walk`, a move along the history, and takes the keyboard out of
    /// a text field when the place changed, so that what is typed next
    /// cannot edit the cue arrived at.  An open search line closes, and the
    /// selection stays where the search put it.
    pub(in crate::front::update) fn walking(
        self,
        walk: impl FnOnce(Self) -> Self,
    ) -> (Self, Task<Message>) {
        let from = self.spot();
        let (app, revealing) = walk(self.without_search()).revealed();
        let leaving = if app.spot() == from {
            Task::none()
        } else {
            unfocus()
        };
        (app, Task::batch([revealing, leaving]))
    }

    /// Goes back along the places that jumps have left.  The outputs view has
    /// always a way out, even where no jump recorded one, as after opening a
    /// show: the cue list that was showing, with the cue that was selected.
    pub(in crate::front::update) fn went_back(self, count: usize) -> Self {
        let here = self.spot();
        let back = self
            .history
            .back(here, count, |spot| alive(&self.workspace, spot));
        match back {
            Some((spot, history)) => Self { history, ..self }.at(spot),
            None if self.navigation.outputs_shown() => {
                let app = self.showing_cues();
                Self {
                    history: app.history.left(here),
                    ..app
                }
            }
            None => self,
        }
    }

    pub(in crate::front::update) fn went_forward(self, count: usize) -> Self {
        let here = self.spot();
        let forward = self
            .history
            .forward(here, count, |spot| alive(&self.workspace, spot));
        match forward {
            Some((spot, history)) => Self { history, ..self }.at(spot),
            None => self,
        }
    }

    #[cfg(test)]
    pub(in crate::front::update) fn can_go_back(&self) -> bool {
        self.back_to().is_some()
    }

    #[cfg(test)]
    pub(in crate::front::update) fn can_go_forward(&self) -> bool {
        self.forward_to().is_some()
    }

    /// Returns the place that going back goes to, which the status bar names
    pub(in crate::front) fn back_to(&self) -> Option<Spot> {
        let here = self.spot();
        self.history
            .back(here, 1, |spot| alive(&self.workspace, spot))
            .map(|(spot, _)| spot)
            .or_else(|| {
                self.navigation
                    .outputs_shown()
                    .then_some(Spot::List(self.navigation.list()))
            })
    }

    /// Returns the place that going forward goes to
    pub(in crate::front) fn forward_to(&self) -> Option<Spot> {
        let here = self.spot();
        self.history
            .forward(here, 1, |spot| alive(&self.workspace, spot))
            .map(|(spot, _)| spot)
    }
}
