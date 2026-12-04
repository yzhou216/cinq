// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Way to read the kept files, which the thread of the keeper answers

use std::{
    path::{Path, PathBuf},
    sync::mpsc,
};

use super::change::Job;
use crate::front::update::show::file::{kept_file, read_kept};

/// Way to read the kept files that the keeper writes.  A file read straight
/// from the disk can lack changes that the thread has yet to make, which
/// brings back older text than the keeper was given, so the thread reads it
/// after every change sent before the asking.
#[derive(Clone)]
pub struct Reader {
    pub(super) unsaved_directory: PathBuf,
    pub(super) jobs: mpsc::Sender<Job>,
}

impl Reader {
    /// Returns the unsaved changes kept for the show in `file`, or for a new
    /// show without one, or none when nothing is kept.  Waits for the
    /// thread of the keeper, so it belongs on a thread of its own.  The
    /// changes must read as a show whose cue files go from `directory`.
    /// Changes that equal the `saved` text of the show file are removed and
    /// read as none.
    pub(in crate::front::update::show) fn read(
        &self,
        file: Option<&Path>,
        directory: &Path,
        saved: Option<&str>,
    ) -> Result<Option<String>, String> {
        self.asked(file, directory, saved)
            .recv()
            .unwrap_or_else(|_| Err("the keeper of unsaved changes has stopped".to_owned()))
    }

    /// Asks the thread for the changes kept for the show in `file`, and
    /// returns the way to its answer.  The thread checks that they read as
    /// a show, since no later change may replace the kept file between the
    /// check and the setting aside of a file that fails it, and likewise
    /// between the check that they equal `saved` and their removal.
    pub(in crate::front::update::show) fn asked(
        &self,
        file: Option<&Path>,
        directory: &Path,
        saved: Option<&str>,
    ) -> mpsc::Receiver<Result<Option<String>, String>> {
        let kept = kept_file(&self.unsaved_directory, file);
        let directory = directory.to_owned();
        let saved = saved.map(str::to_owned);
        let (reply, answer) = mpsc::channel();
        // A thread that has ended drops the job and with it `reply`, which
        // the reader takes for the answer that the keeper has stopped, and
        // a reader that has gone wants no answer
        let _ = self.jobs.send(Job::After(Box::new(move || {
            let _ = reply.send(read_kept(&kept, &directory, saved.as_deref()));
        })));
        answer
    }
}
