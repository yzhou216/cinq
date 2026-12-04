// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Editing the search line with the keys of Vim's command line that recall
//! a search: `ArrowUp` and `ArrowDown` recall the older and newer searches that
//! start with the text typed
//!
//! Each recall moves the cursor of the field to the end of the text, as Vim
//! leaves it after a recall.  Control+w and Control+u act at the caret of
//! the field, as in any text field, through the region that keeps the keys.

use iced::{Task, widget::operation};

use super::{Search, Searched};
use crate::front::{App, Direction, Message, layout, message::LineKey};

/// Most searches that the history keeps
const HISTORY: usize = 50;

/// Where the keys of recall are in the history, and the text typed before
/// the first of them, which they match against and which the keys of a
/// newer search give back
#[derive(Debug, Clone)]
pub(super) struct Recall {
    typed: String,
    /// Place in the history of the search recalled
    at: usize,
}

impl Searched {
    /// Returns the search accepted last with `text` and its direction, and
    /// `text` the newest in the history, once, without the oldest past
    /// [`HISTORY`]
    pub(in crate::front::update) fn accepting(self, text: String, direction: Direction) -> Self {
        let history: Vec<String> = self
            .history
            .into_iter()
            .filter(|old| *old != text)
            .chain([text.clone()])
            .collect();
        let past = history.len().saturating_sub(HISTORY);
        Self {
            text,
            direction,
            history: history.into_iter().skip(past).collect(),
        }
    }
}

impl App {
    /// Applies a key of the command line to the text of the search line,
    /// which selects the row that the new text matches, as typing does
    pub(in crate::front::update) fn search_edited(self, key: LineKey) -> (Self, Task<Message>) {
        let Some(search) = self.typing.search() else {
            return (self, Task::none());
        };
        let Some((text, recall)) = self.recalled(search, key) else {
            return (self, Task::none());
        };
        // Search recalled that reads as the text typed still takes its place
        // in the history, so that the next recall goes on past it, as in Vim
        if text == search.text {
            let typing = self
                .typing
                .with_search_changed(|search| Search { recall, ..search });
            return (Self { typing, ..self }, Task::none());
        }
        let (app, task) = self.search_typed(text);
        let typing = app
            .typing
            .with_search_changed(|search| Search { recall, ..search });
        (
            Self { typing, ..app },
            task.chain(operation::move_cursor_to_end(layout::SEARCH)),
        )
    }

    /// Returns the text of the nearest older or newer search that starts
    /// with the text typed, with where it is in the history, or the text
    /// typed when there is no newer one
    fn recalled(&self, search: &Search, key: LineKey) -> Option<(String, Option<Recall>)> {
        let history = &self.typing.searched().history;
        let Recall { typed, at } = search.recall.clone().unwrap_or(Recall {
            typed: search.text.clone(),
            at: history.len(),
        });
        let starts = |index: &usize| history[*index].starts_with(&typed);
        let found = match key {
            LineKey::Older => (0..at).rev().find(starts),
            LineKey::Newer => (at + 1..history.len()).find(starts),
        };
        match found {
            Some(at) => Some((history[at].clone(), Some(Recall { typed, at }))),
            None if key == LineKey::Newer && search.recall.is_some() => Some((typed, None)),
            None => None,
        }
    }
}
