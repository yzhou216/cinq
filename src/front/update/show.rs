// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shows that the operator opens and saves, and the unsaved changes that
//! cinq keeps for them
//!
//! Opening and saving read and write the file on a thread of their own, and
//! the kept changes are read on the thread of the [`Keeper`], after the
//! changes it has yet to write.  As changes happen, the [`Keeper`] writes the
//! unsaved ones to a file in the state directory of cinq, so that neither
//! closing the window, nor opening another show, nor a crash loses them.  The
//! next opening of the show reads them back as one change, which undo takes
//! back to the show as saved, so that nothing has to ask first.

mod file;
mod keeper;
mod names;
mod opening;
mod saving;
#[cfg(test)]
pub(super) mod tests;

use std::{
    borrow::Cow,
    env,
    path::{self, Path, PathBuf},
};

use iced::Task;

use super::{
    chooser::{Chooser, Filter, Purpose},
    on_own_thread,
};
use crate::{
    back::Revision,
    front::{App, Message, files::read},
};
pub use keeper::{Keeper, Keeping, Reader, Settler};
pub(super) use names::with_extension;
use names::{EXTENSION, chooser, named};

/// Identity of a show on screen: the serial number of the opening that
/// brought it, which tells a show that moved to another file apart from
/// another show, so that a result that comes back for a show that has gone
/// leaves the show that stands alone
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShowId(u64);

impl ShowId {
    /// Returns the identity of the show that the next opening brings
    pub(in crate::front) fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

#[derive(Default)]
pub struct Show {
    id: ShowId,
    /// File that holds the show, or none for a show not saved yet
    file: Option<PathBuf>,
    /// Revision of the show as its file holds it
    saved: Revision,
    /// Revision of the show as it stands, which tells whether the show has
    /// unsaved changes without writing out its text
    revision: Revision,
    /// Count of the changes to the show or to its file
    version: u64,
    /// Serial of the newest save whose result has come in, so that the result
    /// of an older one that ends late changes nothing
    written: u64,
}

impl Show {
    pub fn has_file(&self) -> bool {
        self.file.is_some()
    }

    pub fn unsaved(&self) -> bool {
        self.revision != self.saved
    }

    pub fn mark(&self) -> &'static str {
        if self.unsaved() { " (unsaved)" } else { "" }
    }

    pub fn name(&self) -> Cow<'_, str> {
        self.file
            .as_deref()
            .and_then(Path::file_name)
            .map_or(Cow::Borrowed("untitled"), |name| name.to_string_lossy())
    }

    pub(super) fn id(&self) -> ShowId {
        self.id
    }

    /// Returns the directory that the relative paths of the files of the
    /// cues go from, or none while the show has no file
    fn directory(&self) -> Option<&Path> {
        self.file.as_deref().and_then(Path::parent)
    }
}

/// What reading a show found, along with the unsaved changes kept for it
#[derive(Debug, Clone)]
pub struct Read {
    /// File of the show, or none for a new show without one
    file: Option<PathBuf>,
    /// Directory that the relative paths of the files of its cues go from
    directory: PathBuf,
    /// Text of the file, or none when there is no such file yet, or why it
    /// cannot be read
    text: Result<Option<String>, String>,
    /// Unsaved changes kept for the show, if there are any, or why they
    /// cannot be read
    kept: Result<Option<String>, String>,
}

impl Read {
    /// A new show finds the files of its cues from the directory that cinq
    /// started in.  A file given by a relative path is taken by its absolute
    /// path from that directory, here once for every way of opening a show,
    /// so that the kept file and the directory of the show do not depend on
    /// where cinq is later.
    fn new(file: Option<PathBuf>, reader: Option<&Reader>) -> Self {
        // A path that cannot be made absolute stays as given
        let file = file.map(|file| path::absolute(&file).unwrap_or(file));
        let directory = directory_of(file.as_deref());
        let text = file.as_deref().map_or(Ok(None), read);
        let saved = text.as_ref().ok().and_then(Option::as_deref);
        let kept = reader.map_or(Ok(None), |reader| {
            reader.read(file.as_deref(), &directory, saved)
        });
        Self {
            file,
            directory,
            text,
            kept,
        }
    }
}

/// Returns the directory that the relative paths of the files of the cues
/// of the show in `file` go from, which for a new show is the directory
/// that cinq started in, or the empty path, which reads as the current
/// directory, where that cannot be found
fn directory_of(file: Option<&Path>) -> PathBuf {
    file.and_then(Path::parent)
        .map_or_else(|| env::current_dir().unwrap_or_default(), Path::to_owned)
}

/// What saving the show found
#[derive(Debug, Clone)]
pub struct Saved {
    /// Identity of the show that was saved, so that a show opened since is
    /// left alone
    show: ShowId,
    /// File that the show went to
    file: PathBuf,
    /// Order in which the save began, among the saves of the run
    serial: u64,
    /// Revision of the show that was written, so that a change made while
    /// the file was being written stays unsaved
    revision: Revision,
    /// Why saving failed, in words that the bar and the sidebar can show,
    /// where standard error holds the whole error with its paths
    result: Result<(), String>,
}

/// Returns the directory that keeps unsaved changes: `cinq/unsaved` in the
/// state directory, or in the directory of local data on platforms without
/// one
pub(super) fn unsaved_directory() -> Option<PathBuf> {
    dirs::state_dir()
        .or_else(dirs::data_local_dir)
        .map(|directory| directory.join("cinq").join("unsaved"))
}

pub(super) fn open(file: Option<PathBuf>, reader: Option<Reader>) -> Task<Message> {
    on_own_thread(move || Read::new(file, reader.as_ref()))
        .map(|read| Message::Opened(Box::new(read)))
}

impl App {
    /// Takes in the revision of the show when it has changed, which a move of
    /// standby or an edit that changes nothing leaves alone, and counts the
    /// change for the keeper
    pub(super) fn with_revision(self) -> Self {
        let revision = self.workspace.revision();
        if revision == self.show.revision {
            return self;
        }
        Self {
            show: Show {
                revision,
                version: self.show.version + 1,
                ..self.show
            },
            notices: self.notices.with_told(None),
            ..self
        }
    }
}
