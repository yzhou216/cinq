// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Saving the show in its file, or in another that the operator chooses

use std::{
    convert, io,
    path::{Path, PathBuf},
};

use iced::Task;

use super::{EXTENSION, Purpose, Saved, Show, chooser, named};
use crate::{
    atomic::{Durability::Synced, next_serial, write_ordered},
    front::{App, Message, Problems, Report, notice::Notice, update::on_own_thread},
    survive::{Worker, survived},
    warn,
};

/// Writes the whole `error` of saving `file` on standard error, with the
/// paths that the screen leaves out, and returns its words for the screen,
/// as `permission denied`.  The temporary file that tempfile creates hides
/// the system's error behind its path, so that only the kind goes on.
pub(super) fn refused(file: &Path, error: &io::Error) -> String {
    warn::once(&format!("cannot save {}: {error}", file.display()));
    warn::words(&io::Error::from(error.kind()))
}

/// Returns what `work` returns, or the reason where it panics, so that a
/// panic ends in the failure to save that the screen tells and not in
/// silence
pub(super) fn survivingly(work: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    survived(Worker::Saving, work).and_then(convert::identity)
}

impl App {
    /// Asks for a chooser of the file to save the show in, which starts in
    /// the directory of the show and offers its name first
    pub(in crate::front::update) fn choosing_file(self) -> Self {
        let name = match &self.show.file {
            Some(_) => self.show.name().into_owned(),
            None => format!("untitled.{EXTENSION}"),
        };
        let chooser = chooser("Save show", self.show.directory(), Purpose::Save(name));
        self.asking(chooser)
    }

    pub(in crate::front::update) fn save(self) -> (Self, Task<Message>) {
        match self.show.file.clone() {
            Some(file) => self.with_task(|app| app.save_to(file)),
            None => (self.choosing_file(), Task::none()),
        }
    }

    /// Relative paths of the files of the cues go from the directory of
    /// `file`
    pub(in crate::front::update) fn save_to(&self, file: PathBuf) -> Task<Message> {
        let show = self.show.id;
        let draft = self.workspace.draft();
        let revision = self.workspace.revision();
        let serial = next_serial();
        // Writing out the text of a large show takes time, which the thread
        // takes rather than the interface
        on_own_thread(move || Saved {
            result: survivingly(|| {
                write_ordered(&file, &draft.show(file.parent()), Synced, serial)
                    .map_err(|error| refused(&file, &error))
            }),
            show,
            file,
            revision,
            serial,
        })
        .map(|saved| Message::Report(Report::Saved(saved)))
    }

    /// The show then goes by the file it went to, with the relative paths of
    /// its cues going from the directory of that file, and any change made
    /// while it was being saved stays unsaved.  A save that ends after another
    /// show has opened leaves that show alone, whether it worked or not, and
    /// so does one that ends after a newer save of the show, whose result
    /// already stands.  A show that has gone keeps its unsaved changes in its
    /// kept file, and standard error holds why its save failed.
    pub(in crate::front::update) fn saved(self, saved: Saved) -> Self {
        // Notices leave out the name of the show, which stands at the left of
        // the bar
        match saved.result {
            _ if saved.serial < self.show.written || saved.show != self.show.id => self,
            Ok(()) => {
                let workspace = match saved.file.parent() {
                    Some(directory) => self.workspace.relocated(directory),
                    None => self.workspace,
                };
                let show = Show {
                    file: Some(saved.file),
                    saved: saved.revision,
                    written: saved.serial,
                    version: self.show.version + 1,
                    ..self.show
                };
                Self {
                    notices: self.notices.with_told(Some(Notice::plain("Saved"))),
                    problems: self.problems.without_files(),
                    workspace,
                    show,
                    ..self
                }
            }
            Err(reason) => Self {
                show: Show {
                    written: saved.serial,
                    ..self.show
                },
                notices: self
                    .notices
                    .with_told(Some(Notice::on_one_line(&format!("Cannot save: {reason}")))),
                problems: Problems {
                    file: Some(format!("Cannot save {}: {reason}", named(&saved.file))),
                    open_failed: false,
                    ..self.problems
                },
                ..self
            },
        }
    }
}
