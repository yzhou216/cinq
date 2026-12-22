// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Adding, moving, and deleting cues around the selection, choosing the
//! files of audio, video, and picture cues, and undoing and redoing changes
//! to the show

mod clipboard;
mod operators;
mod stopping;
mod turning;

use iced::Task;
use itertools::Itertools;

use clipboard::PASTE_LIMIT;
pub(in crate::front) use clipboard::{Clipboard, Clipped};
pub(super) use clipboard::{EMPTY, Register};
pub(super) use stopping::Stopping;

use crate::{
    back::{Command, CueId, Medium},
    front::{App, Message, Side, Tab},
};

impl App {
    /// Adds `count` cues in a row next to the selection, at most as many as
    /// one paste adds, and selects the last of them, as Vim leaves its
    /// cursor on the last line that `3o` inserts.  The inspector shows its
    /// Basics tab, which holds the File field that a new cue needs first.
    pub(super) fn with_new_cue(self, side: Side, count: usize) -> Self {
        let first = self.workspace.next_cue_id();
        let add = Command::Add {
            list: self.navigation.list(),
            kind: self.new_kind,
            at: side.place(self.selected_here()),
            count: count.min(PASTE_LIMIT),
        };
        let app = self.send(add);
        let last = app
            .workspace
            .next_cue_id()
            .and_then(|next| next.0.checked_sub(1))
            .map(CueId)
            .filter(|last| first.is_some_and(|first| last.0 >= first.0));
        let tab = last.map_or(app.navigation.tab(), |_| Tab::Basics);
        Self {
            navigation: app.navigation.with_tab(tab),
            ..app
        }
        .showing(last, None)
    }

    /// Makes cue `id` play or show the `file` that was chosen, which names
    /// the cue after the file as [`crate::back::Cue::playing`] says
    pub(super) fn with_file(self, id: CueId, file: String) -> Self {
        let playing = self.workspace.cue(id).map(|cue| cue.playing(file));
        self.send_all(playing.map(|edit| Command::Edit(id, edit)))
    }

    /// Opens the chooser of a file for cue `id` that offers the files of
    /// the medium of the cue, or closes it at once where the cue is gone or
    /// its kind names no file
    pub(super) fn choose_cue_file(&self, id: CueId) -> Task<Message> {
        let Some((cue, medium)) = self
            .workspace
            .cue(id)
            .and_then(|cue| cue.kind.medium().map(|medium| (cue, medium)))
        else {
            return Task::done(Message::ChooserClosed);
        };
        let (title, filter) = match medium {
            Medium::Sound => ("Choose sound file", "Sound files"),
            Medium::Video => ("Choose video file", "Video files"),
            Medium::Picture => ("Choose picture file", "Picture files"),
        };
        // File choosers on GNU/Linux tell endings apart by case
        let endings = medium
            .endings()
            .iter()
            .flat_map(|ending| [ending.to_string(), ending.to_uppercase()])
            .collect_vec();
        let chooser = rfd::AsyncFileDialog::new()
            .set_title(title)
            .add_filter(filter, &endings)
            .add_filter("All files", &["*"])
            .set_directory(self.workspace.file_directory(cue));
        let show = self.show.id();
        Task::future(chooser.pick_file()).then(move |chosen| {
            let file = chosen.map(|chosen| Message::FileChosen(show, id, chosen.path().to_owned()));
            Task::batch(file.map(Task::done)).chain(Task::done(Message::ChooserClosed))
        })
    }

    pub(super) fn with_selected_moved(self, by: isize) -> Self {
        let moved = self.selected_here().map(|cue| Command::Move { cue, by });
        self.send_all(moved)
    }

    pub(super) fn without_selected(self, count: usize) -> Self {
        self.taking_away(count, Command::Delete)
    }

    /// Removes the selected row and the rows below it, as many as `count`
    /// holds, with the command that `remove` makes of their identities
    fn taking_away(self, count: usize, remove: fn(Vec<CueId>) -> Command) -> Self {
        let Some(first) = self.selected_row() else {
            return self;
        };
        let ids = self.ids_from(first, count);
        self.send(remove(ids)).showing(None, Some(first))
    }

    /// Moves the selected row and the rows below it, as many as `count`
    /// holds, with the command that `regroup` makes of their identities,
    /// into the group above or out of their groups.  The selection stays on
    /// the first of them, as it does for a move.
    pub(super) fn regrouped(self, count: usize, regroup: fn(Vec<CueId>) -> Command) -> Self {
        let regrouping = self
            .selected_row()
            .map(|first| regroup(self.ids_from(first, count)));
        self.send_all(regrouping)
    }

    /// Returns the identities of the cues that `count` rows of the current
    /// list from the row `first` down show, which stand for the cues that a
    /// collapsed group holds, as an expanded group stands for its own
    fn ids_from(&self, first: usize, count: usize) -> Vec<CueId> {
        let cues = &self.current().cues;
        self.shown_cues_from(first, count)
            .into_iter()
            .map(|index| cues[index].id)
            .collect()
    }

    /// Selects a cue that a change touched, if it is still there.  A
    /// selected cue that the change took away, from the row `row`, leaves
    /// the selection to the cue that has taken its place, or to the last
    /// cue when none has.
    fn showing(self, cue: Option<CueId>, row: Option<usize>) -> Self {
        let gone = |id: &CueId| self.workspace.cue(*id).is_none();
        match cue.filter(|id| !gone(id)) {
            Some(id) => self.with_selection(id),
            None if self.navigation.selected().as_ref().is_some_and(gone) => match row {
                Some(row) => self.at_row(row + 1),
                None => Self {
                    navigation: self.navigation.with_selected(None),
                    ..self
                },
            },
            None => self,
        }
    }
}
