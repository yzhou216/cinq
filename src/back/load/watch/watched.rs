// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! List of the files to watch, kept from one message to the next
//!
//! Listing the files that cues have read joins a path for each, which for a
//! show of thousands of files costs about a millisecond, too much for every
//! message.  [`Watched`] keeps the list with what it follows from besides
//! the cues: the show, its revision, the count of the changes to what cues
//! hold of their files, the directory that relative paths start from, and
//! the cues that run.  A change to the media or the stamp of a cue raises
//! the count, and every other change to the cues alters the revision, so
//! that the list stands as long as these do, and comparing them costs no
//! listing.

use std::{
    hash::{Hash, Hasher},
    path::PathBuf,
    sync::Arc,
};

use super::Watch;
use crate::back::{CueId, Revision, Workspace};

/// Files that cues have read, with what they were listed from
#[derive(Debug, Clone, Default)]
pub struct Watched<S> {
    /// What the files were listed from, or none before the first listing
    from: Option<Sources<S>>,
    /// Count of the listings that found other files, which identifies the
    /// watch, so that a listing that finds the same files keeps it going
    serial: u64,
    files: Arc<[Watch]>,
}

/// What the files to watch follow from, besides the cues
#[derive(Debug, Clone, PartialEq, Eq)]
struct Sources<S> {
    /// Identity of the opening that brought the show
    show: S,
    revision: Revision,
    reads: u64,
    directory: PathBuf,
    /// Cues that run, whose files the watch leaves to the end of their runs
    running: Vec<CueId>,
}

impl<S: Copy + PartialEq> Watched<S> {
    /// Returns the files that the cues of `workspace`, of the show opened as
    /// `show`, have read: these where nothing that they follow from has
    /// changed, and otherwise the files listed anew, under another identity
    /// where they differ
    pub fn of(self, workspace: &Workspace, show: S) -> Self {
        if self
            .from
            .as_ref()
            .is_some_and(|from| from.stand(workspace, show))
        {
            return self;
        }
        let files: Arc<[Watch]> = Watch::all(workspace, workspace.to_recheck()).into();
        Self {
            from: Some(Sources::of(workspace, show)),
            serial: if files == self.files {
                self.serial
            } else {
                self.serial.wrapping_add(1)
            },
            files,
        }
    }

    pub fn files(&self) -> Arc<[Watch]> {
        Arc::clone(&self.files)
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

/// Identity of the watch, which changes only with the files
impl<S> Hash for Watched<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.serial.hash(state);
    }
}

impl<S: Copy + PartialEq> Sources<S> {
    fn of(workspace: &Workspace, show: S) -> Self {
        Self {
            show,
            revision: workspace.revision(),
            reads: workspace.reads(),
            directory: workspace.relative_root().to_owned(),
            running: workspace.active().iter().map(|active| active.id).collect(),
        }
    }

    /// Returns whether `workspace` and `show` stand as they were, without
    /// copying any of them
    fn stand(&self, workspace: &Workspace, show: S) -> bool {
        self.show == show
            && self.reads == workspace.reads()
            && self.revision == workspace.revision()
            && self.directory == workspace.relative_root()
            && self
                .running
                .iter()
                .copied()
                .eq(workspace.active().iter().map(|active| active.id))
    }
}
