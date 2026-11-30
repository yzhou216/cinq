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
mod opening;
mod saving;
#[cfg(test)]
mod tests;

use std::{
    borrow::Cow,
    env,
    path::{Path, PathBuf},
};

use iced::Task;

use super::on_own_thread;
use crate::{
    back::Revision,
    front::{App, Message, files::read},
};
pub use keeper::{Keeper, Reader};

const EXTENSION: &str = "cinq.toml";

#[derive(Default)]
pub struct Show {
    /// Serial number of the opening that brought the show, which tells a
    /// show that moved to another file apart from another show
    id: u64,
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
    #[cfg(test)]
    pub(in crate::front) fn in_file(file: impl Into<PathBuf>) -> Self {
        Self {
            file: Some(file.into()),
            ..Self::default()
        }
    }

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

    pub(super) fn id(&self) -> u64 {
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
    /// started in.
    fn new(file: Option<PathBuf>, reader: Option<&Reader>) -> Self {
        let directory = file
            .as_deref()
            .and_then(Path::parent)
            .map_or_else(|| env::current_dir().unwrap_or_default(), Path::to_owned);
        let text = file.as_deref().map_or(Ok(None), read);
        let kept = reader.map_or(Ok(None), |reader| reader.read(file.as_deref(), &directory));
        Self {
            file,
            directory,
            text,
            kept,
        }
    }
}

/// What saving the show found
#[derive(Debug, Clone)]
pub struct Saved {
    /// Identity of the show that was saved, so that a show opened since is
    /// left alone
    show: u64,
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

fn chooser(directory: Option<&Path>) -> rfd::AsyncFileDialog {
    let chooser = rfd::AsyncFileDialog::new().add_filter("Shows", &[EXTENSION]);
    match directory {
        Some(directory) => chooser.set_directory(directory),
        None => chooser,
    }
}

/// Returns the name of `file`, or the whole path where it has none, which
/// the sidebar shows rather than a path that it would cut short
fn named(file: &Path) -> Cow<'_, str> {
    file.file_name()
        .map_or_else(|| file.to_string_lossy(), |name| name.to_string_lossy())
}

/// Returns `file` with the ending of a show in place of any `.toml` or
/// `.cinq.toml` that it has, so that a typed name saves the same file with
/// or without the ending.  The save panel of Darwin may add a `.toml` to the
/// ending that the operator typed, which this takes away.  A typed
/// `NAME.toml` therefore saves `NAME.cinq.toml`.
fn with_extension(file: &Path) -> PathBuf {
    match file.file_name().and_then(|name| name.to_str()) {
        Some(name) => file.with_file_name(format!("{}.{EXTENSION}", without_ending(name))),
        None => file.with_added_extension(EXTENSION),
    }
}

/// Returns `name` without its `.toml` endings and the `.cinq` before them, or
/// `name` whole where that leaves nothing.  Other dotted names, such as
/// `storm.v2`, keep their dot.
fn without_ending(name: &str) -> &str {
    let untoml = name.trim_end_matches(".toml");
    let bare = if untoml.len() == name.len() {
        name
    } else {
        untoml.strip_suffix(".cinq").unwrap_or(untoml)
    };
    if bare.is_empty() { name } else { bare }
}
