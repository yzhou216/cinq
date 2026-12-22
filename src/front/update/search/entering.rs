// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Typing into the search line, and accepting its text

use iced::Task;

use super::{
    Search, Searched, continued,
    matching::{found, wrapped},
};
use crate::front::{App, Message, update::focus::unfocus};

impl App {
    /// Takes the text that the operator typed into the line, and selects
    /// the first row after where the search began that matches it, or else
    /// the row where the search began.  Backspace on a line with no text
    /// closes it.
    pub(in crate::front::update) fn search_typed(self, text: String) -> (Self, Task<Message>) {
        let app = self.search_retaken();
        let Some(search) = app.typing.search() else {
            return (app, Task::none());
        };
        if text.is_empty() && search.text.is_empty() {
            return app.search_cancelled().revealed_unfocused();
        }
        let (began, direction) = (search.began, search.direction);
        let row = app.position_of(began);
        let matched = found(&search.taken.rows, &text, row, direction);
        let missed = !text.is_empty() && matched.is_none();
        let went_round = wrapped(row, matched, direction);
        let app = Self {
            typing: app.typing.with_search_changed(|search| Search {
                text,
                missed,
                warned: missed,
                recall: None,
                ..search
            }),
            notices: app
                .notices
                .with_remark(went_round.then(|| continued(direction))),
            ..app
        };
        app.search_reclosed()
            .selecting_position(matched.or(row))
            .search_previewed()
            .revealed()
    }

    /// Accepts the text of the line, and remembers it for the keys of the
    /// next and previous match.  A line with no text repeats the search
    /// accepted last, in the direction of the line, as Vim does, and one with
    /// text that no row matches stays open, so that it can tell so.
    pub(in crate::front::update) fn search_accepted(self) -> (Self, Task<Message>) {
        let Some(search) = self.typing.search() else {
            return (self, Task::none());
        };
        if search.text.is_empty() {
            let searched = Searched {
                direction: search.direction,
                ..self.typing.searched().clone()
            };
            let (app, task) = Self {
                typing: self.typing.with_searched(searched),
                ..self
            }
            .search_cancelled()
            .search_stepped(1);
            return (app, Task::batch([task, unfocus()]));
        }
        if search.missed {
            return (self.warned(true), Task::none());
        }
        let began = search.began;
        let searched = self
            .typing
            .searched()
            .clone()
            .accepting(search.text.clone(), search.direction);
        let went_round = wrapped(self.position_of(began), self.position(), searched.direction);
        let remark = went_round.then(|| continued(searched.direction));
        // Moves of the preview were no jumps, so the jump is the one from
        // where the search began to the match
        Self {
            typing: self.typing.with_search(None).with_searched(searched),
            notices: self.notices.with_remark(remark),
            ..self
        }
        .jumped_from(began)
        .revealed_unfocused()
    }
}
