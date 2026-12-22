// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! File choosers, which a message describes and the state keeps until the
//! update of [`Cinq`](crate::front::Cinq) opens them
//!
//! rfd builds a dialog only on the main thread on Darwin, which runs the
//! update, so only [`Chooser::opened`] builds one, there, and the rest of
//! the update, which the tests run off the main thread, deals in the
//! description alone.

#[cfg(test)]
mod tests;

use std::path::PathBuf;

use iced::Task;
use rfd::AsyncFileDialog;

use super::{
    Reader, ShowId,
    show::{open, with_extension},
};
use crate::{
    back::CueId,
    front::{App, Message},
};

/// File chooser that a message asks for: its title, the filters that it
/// offers, the directory where it starts, and what it is for
#[derive(Clone, Debug, PartialEq)]
pub(in crate::front) struct Chooser {
    pub(super) title: &'static str,
    pub(super) filters: Vec<Filter>,
    pub(super) directory: Option<PathBuf>,
    pub(super) purpose: Purpose,
}

/// Name of a filter of a chooser, and the endings of the files that it
/// offers
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Filter {
    pub(super) name: &'static str,
    pub(super) endings: Vec<String>,
}

/// What a chooser is for, which tells whether it picks a file to open or
/// one to save in, and what the file chosen becomes
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Purpose {
    /// Opening a show from the file chosen, which is read along with the
    /// unsaved changes kept for it
    Open,
    /// Saving the show in the file chosen, whose name the chooser offers
    /// first as the one held
    Save(String),
    /// Playing or showing the file chosen in cue `cue` of the show whose
    /// opening is `show`, after which the chooser tells that it closed,
    /// with a file or not
    Cue { show: ShowId, cue: CueId },
}

impl Chooser {
    /// Builds the dialog of rfd that the chooser describes, on the thread
    /// that calls it, and returns the task that waits for the answer and
    /// turns it into messages.  A show chosen for opening is read with
    /// `reader`.
    pub(super) fn opened(self, reader: Option<Reader>) -> Task<Message> {
        let dialog = self.filters.iter().fold(
            AsyncFileDialog::new().set_title(self.title),
            |dialog, filter| dialog.add_filter(filter.name, &filter.endings),
        );
        let dialog = match self.directory {
            Some(directory) => dialog.set_directory(directory),
            None => dialog,
        };
        let chosen = match &self.purpose {
            Purpose::Save(name) => Task::future(dialog.set_file_name(name).save_file()),
            Purpose::Open | Purpose::Cue { .. } => Task::future(dialog.pick_file()),
        };
        let purpose = self.purpose;
        chosen.then(move |file| {
            purpose.answer(file.map(|file| file.path().to_owned()), reader.clone())
        })
    }
}

impl Purpose {
    /// Returns the task that the `file` chosen, or none, becomes
    fn answer(&self, file: Option<PathBuf>, reader: Option<Reader>) -> Task<Message> {
        match (self, file) {
            (Self::Open, Some(file)) => open(Some(file), reader),
            (Self::Save(_), Some(file)) => Task::done(Message::SaveTo(with_extension(&file))),
            (Self::Open | Self::Save(_), None) => Task::none(),
            (&Self::Cue { show, cue }, file) => {
                let chosen = file.map(|file| Task::done(Message::FileChosen(show, cue, file)));
                Task::batch(chosen).chain(Task::done(Message::ChooserClosed))
            }
        }
    }
}

impl App {
    /// Asks for `chooser`, which the update opens once the message is
    /// applied
    pub(super) fn asking(self, chooser: Chooser) -> Self {
        Self {
            chooser: Some(chooser),
            ..self
        }
    }

    /// Returns the state without the chooser that it asks for, along with
    /// that chooser
    pub(super) fn without_chooser(self) -> (Self, Option<Chooser>) {
        let chooser = self.chooser;
        (
            Self {
                chooser: None,
                ..self
            },
            chooser,
        )
    }
}
