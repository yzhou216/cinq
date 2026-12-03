// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which kept files a show wants, and which it leaves behind

use std::path::PathBuf;

use itertools::Itertools;

use super::{Keeper, Keeping};
use crate::front::update::show::{Show, file::kept_file};

impl Keeper {
    /// Returns the kept file that holds the unsaved changes of `show`, or
    /// none when the show has none or the platform has no directory
    pub(super) fn wanted_file(&self, show: &Show) -> Option<PathBuf> {
        self.unsaved_directory
            .as_deref()
            .filter(|_| show.unsaved())
            .map(|directory| kept_file(directory, show.file.as_deref()))
    }

    /// Takes the kept file written last, and returns it with the kept file
    /// of a file that `show` was saved over, if the keeper has seen the
    /// show before, unless either is the `wanted` file
    pub(super) fn left_behind(
        &mut self,
        show: &Show,
        same_show: bool,
        wanted: Option<&PathBuf>,
    ) -> Vec<PathBuf> {
        let gone = self
            .kept
            .take()
            .filter(|(id, kept)| *id == show.id && wanted != Some(kept))
            .map(|(_, kept)| kept);
        // A show saved over another file leaves that file's own kept changes
        // behind, which would come back as unsaved changes to what was saved
        let saved_over = self
            .unsaved_directory
            .as_deref()
            .zip(show.file.as_deref())
            .filter(|_| same_show && !show.unsaved())
            .map(|(directory, file)| kept_file(directory, Some(file)));
        gone.into_iter().chain(saved_over).unique().collect()
    }

    /// Returns the failure of keeping the unsaved changes of `show` where
    /// the platform has no directory to keep them in
    pub(super) fn lacking_directory(&self, show: &Show) -> Option<Keeping> {
        (self.unsaved_directory.is_none() && show.unsaved()).then(|| {
            Keeping::Failed(
                "Cannot keep the unsaved changes: there is no state directory".to_owned(),
            )
        })
    }
}
