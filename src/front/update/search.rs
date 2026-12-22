// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Searching the rows in the main window, the cues of the list on screen or
//! the outputs, by the text of their columns, as Vim searches text
//!
//! A search finds the cues that a collapsed group hides, as Vim's finds text
//! in a closed fold, and selecting one expands the groups that hide it.  The
//! groups that the preview opens close again once the match moves elsewhere
//! or the search is cancelled, while accepting the search keeps them open.
//!
//! The search line opens at the left of the status bar, and the selection
//! follows the text typed, as with Vim's `incsearch`.  A search looks from
//! the row after the selection, or the row before it going up, and ends on
//! the selection itself.  Enter accepts the search, and Escape or Backspace
//! on an empty line gives the selection back to where it began.  The keys of
//! the next match repeat the search accepted last in its direction, and
//! those of the previous match in the other, wrapping around at either end
//! of the list, as `wrapscan` does.  The jumps of a search are the one that
//! Enter accepts, from where the search began to the match, and each step to
//! the next or previous match.  The moves made while typing and a cancel are
//! no jumps.  Every move that a search makes goes through
//! [`App::selecting_position`].

mod entering;
mod line;
mod matching;
mod previewing;
mod state;
mod stepping;

use iced::{Task, widget::operation};

use super::{focus::unfocus, keys::MAIN_WINDOW};
use crate::front::{App, Direction, Message, layout};
use matching::Folded;
pub(in crate::front) use state::{Search, Searched};
use state::{Source, Taken};

/// What the status bar tells when a search goes past the end of the list and
/// goes on from the other end, as Vim tells when the search hits the bottom
fn continued(direction: Direction) -> &'static str {
    match direction {
        Direction::Forward => "Search continued at the top",
        Direction::Backward => "Search continued at the bottom",
    }
}

impl App {
    /// Opens the search line, and gives it the keyboard.  No field takes
    /// the keyboard while the stage window has it, since the keys typed
    /// there would never reach the field, so that the status bar says that
    /// the main window takes the key.
    pub(in crate::front) fn searching(self, direction: Direction) -> (Self, Task<Message>) {
        if self.stage.has_keyboard() {
            return (
                Self {
                    notices: self.notices.with_remark(Some(MAIN_WINDOW)),
                    ..self
                },
                Task::none(),
            );
        }
        let search = Search::opened_at(self.spot(), direction, self.search_taken());
        (
            Self {
                typing: self.typing.with_search(Some(search)),
                ..self
            },
            operation::focus(layout::SEARCH),
        )
    }

    /// Returns what the texts of a search line are taken from: the rows,
    /// the show, and the files that its cues have read, as they stand.  The
    /// groups that are collapsed count for nothing, as the preview of a match
    /// expands and closes them, and the texts stay the same.
    fn search_source(&self) -> Source {
        Source {
            rows: self.rows(),
            show: self.show.id(),
            revision: self.workspace.revision().without_folds(),
            reads: self.workspace.reads(),
        }
    }

    /// Returns the texts of the rows, folded, as a search line takes them
    fn search_taken(&self) -> Taken {
        Taken {
            from: self.search_source(),
            rows: Folded::of(self.row_texts()),
        }
    }

    /// Takes the texts of the rows anew into the search line, if it is open,
    /// where the rows or the show have changed since it took them.  The
    /// texts of a show of thousands of cues take a while to work out, which
    /// each key typed would otherwise wait for.
    fn search_retaken(self) -> Self {
        let source = self.search_source();
        if self
            .typing
            .search()
            .is_none_or(|search| search.taken.from == source)
        {
            return self;
        }
        let taken = self.search_taken();
        Self {
            typing: self
                .typing
                .with_search_changed(|search| Search { taken, ..search }),
            ..self
        }
    }

    fn warned(self, warned: bool) -> Self {
        Self {
            typing: self
                .typing
                .with_search_changed(|search| Search { warned, ..search }),
            ..self
        }
    }

    /// Closes the line, if it is open, and puts the selection back where
    /// the search began
    pub(super) fn search_cancelled(self) -> Self {
        let Some(began) = self.typing.search().map(|search| search.began) else {
            return self;
        };
        let row = self.position_of(began);
        self.search_reclosed()
            .selecting_position(row)
            .without_search()
    }

    /// Closes the line as [`App::search_cancelled`] does, if it is open, and
    /// brings the selection that it put back into view, which leaves the view
    /// alone where no line was open
    pub(super) fn search_abandoned(self) -> (Self, Task<Message>) {
        if self.typing.search().is_some() {
            self.search_cancelled().revealed()
        } else {
            (self, Task::none())
        }
    }

    /// Closes the line and keeps the selection where it is
    pub(super) fn without_search(self) -> Self {
        Self {
            typing: self.typing.with_search(None),
            ..self
        }
    }

    pub(super) fn search_settled(self) -> Self {
        self.warned(false)
    }

    fn revealed_unfocused(self) -> (Self, Task<Message>) {
        let (app, reveal) = self.revealed();
        (app, Task::batch([reveal, unfocus()]))
    }
}
