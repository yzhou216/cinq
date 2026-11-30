// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keeper of unsaved changes, and the thread of its own that writes and
//! reads the kept files of their shows

mod change;
mod drafts;
mod reader;
mod work;

use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};

use itertools::Itertools;

use super::{Show, file::kept_file};
use crate::back::{Draft, Workspace};
use change::{Change, Job};
use drafts::{Slot, Waiting, locked};
pub use reader::Reader;
use work::work;

/// Longest that closing the window waits for the thread of the keeper
const CLOSING: Duration = Duration::from_secs(5);

/// The keeper decides at once what to write and what to remove, and leaves
/// the writing to a thread of its own, so that a slow disk never holds up
/// GO, Panic, or the clock.  The thread makes the changes in the order that
/// they came, makes only the newest change to a file while several wait,
/// and makes every change sent to it before the keeper goes, as the keeper
/// does when the window closes.  The same thread reads the kept files for
/// the [`Reader`]s, each after the changes that came before the asking.
pub struct Keeper {
    /// Directory that keeps unsaved changes, if the platform has one
    unsaved_directory: Option<PathBuf>,
    /// Identity and version of the show last seen
    seen: Option<(u64, u64)>,
    /// Kept file written last, with the identity of its show
    kept: Option<(u64, PathBuf)>,
    /// Way to the thread that makes the changes to the kept files, which
    /// closes when the keeper and its readers go, so that the thread ends
    jobs: mpsc::Sender<Job>,
    /// Why the changes that failed did, in the order that they failed
    failures: mpsc::Receiver<String>,
    /// Newest draft that waits to be written, for each file, so that a disk
    /// that hangs holds one draft per file whatever the changes
    waiting: Waiting,
    /// Count of the drafts that started waiting, which tells a token apart
    started: u64,
}

impl Keeper {
    pub fn new(unsaved_directory: Option<PathBuf>) -> Self {
        let (jobs, waiting) = mpsc::channel();
        let (failed, failures) = mpsc::channel();
        let drafts = Waiting::default();
        thread::spawn({
            let drafts = Arc::clone(&drafts);
            move || work(&waiting, &failed, &drafts)
        });
        Self {
            unsaved_directory,
            seen: None,
            kept: None,
            jobs,
            failures,
            waiting: drafts,
            started: 0,
        }
    }

    /// Keeps the unsaved changes of `show` in its kept file, and removes the
    /// kept files that no longer apply: that of a show without changes, that
    /// of the file the show had before it moved, and that of a file the show
    /// is saved over.  The text of the kept file is that of `workspace`, which
    /// the thread writes out from a copy, so that only the newest of the
    /// changes that wait costs the time of writing it out.  The kept file of
    /// another show stays, for that show to bring back.  Returns why keeping
    /// failed, if it did.  A change that fails on the thread is told at a
    /// later call, once the thread has tried it.
    pub fn keep(&mut self, show: &Show, workspace: &Workspace) -> Option<String> {
        let failed = self.failures.try_iter().last();
        if self.seen == Some((show.id, show.version)) {
            return failed;
        }
        let same_show = self.seen.is_some_and(|(id, _)| id == show.id);
        self.seen = Some((show.id, show.version));
        let wanted = self
            .unsaved_directory
            .as_deref()
            .filter(|_| show.unsaved())
            .map(|directory| kept_file(directory, show.file.as_deref()));
        let gone = self
            .kept
            .take()
            .filter(|(id, kept)| *id == show.id && wanted.as_ref() != Some(kept))
            .map(|(_, kept)| kept);
        // A show saved over another file leaves that file's own kept changes
        // behind, which would come back as unsaved changes to what was saved
        let saved_over = self
            .unsaved_directory
            .as_deref()
            .zip(show.file.as_deref())
            .filter(|_| same_show && !show.unsaved())
            .map(|(directory, file)| kept_file(directory, Some(file)));
        gone.into_iter()
            .chain(saved_over)
            .unique()
            .for_each(|gone| self.remove(gone));
        if let Some(wanted) = &wanted {
            self.write(
                wanted,
                workspace.draft(),
                show.directory().map(Path::to_owned),
            );
        }
        self.kept = wanted.map(|wanted| (show.id, wanted));
        failed.or_else(|| {
            (self.unsaved_directory.is_none() && show.unsaved())
                .then(|| "Cannot keep the unsaved changes: there is no state directory".to_owned())
        })
    }

    /// Returns the way to read the kept files, or none when the platform
    /// has no directory to keep them in
    pub fn reader(&self) -> Option<Reader> {
        self.unsaved_directory
            .clone()
            .map(|unsaved_directory| Reader {
                unsaved_directory,
                jobs: self.jobs.clone(),
            })
    }

    /// Has the thread remove `file`, which also drops the draft that waits
    /// for it, since the removal is newer
    fn remove(&self, file: PathBuf) {
        locked(&self.waiting).remove(&file);
        self.send(Change::Remove(file));
    }

    /// Leaves `draft` for the thread to write to `file`.  A draft that
    /// already waits for the file gives way to this newer one, with no new
    /// token, so that the queue holds no more than one draft per file.
    fn write(&mut self, file: &Path, draft: Draft, directory: Option<PathBuf>) {
        let mut waiting = locked(&self.waiting);
        let started = self.started + 1;
        let slot = Slot {
            started: waiting.get(file).map_or(started, |old| old.started),
            draft: Box::new(draft),
            directory,
        };
        let token = waiting.insert(file.to_owned(), slot).is_none();
        drop(waiting);
        if token {
            self.started = started;
            self.send(Change::Write(file.to_owned(), started));
        }
    }

    /// Sends `change` to the thread, which lives as long as the way to it,
    /// so that sending cannot fail
    fn send(&self, change: Change) {
        let _ = self.jobs.send(Job::Change(change));
    }

    /// Has the thread run `then` once it has made every change sent before
    pub(super) fn after(&self, then: impl FnOnce() + Send + 'static) {
        let _ = self.jobs.send(Job::After(Box::new(then)));
    }

    /// Returns how many drafts wait for the thread, which only the tests need
    #[cfg(test)]
    pub(super) fn drafts_waiting(&self) -> usize {
        locked(&self.waiting).len()
    }

    /// Waits for the thread to make every change sent to it so far, which only
    /// the tests need, since closing the window must not wait without end
    #[cfg(test)]
    pub(super) fn settled(&self) {
        let _ = self.settling().recv();
    }

    /// Waits for the thread to make every change sent to it so far, for
    /// `limit` at most, and returns whether it did
    pub(super) fn settled_within(&self, limit: Duration) -> bool {
        self.settling().recv_timeout(limit).is_ok()
    }

    /// Returns the receiver that hears once the thread has made every change
    /// sent so far
    fn settling(&self) -> mpsc::Receiver<()> {
        let (done, settled) = mpsc::channel();
        self.after(move || {
            let _ = done.send(());
        });
        settled
    }
}

impl Drop for Keeper {
    /// Waits for the thread to make every change sent to it, so that
    /// closing the window loses none, for [`CLOSING`] at most, since a disk
    /// that hangs must not keep the process alive after its window has gone
    fn drop(&mut self) {
        self.settled_within(CLOSING);
    }
}
