// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Watching the files that cues have read, for one that has changed, gone,
//! or come back
//!
//! A thread of its own looks at the stamp of each file at an interval, off
//! the update loop, and wakes the interface only for a file that differs
//! from what the cue read.  A show whose files stay as they are costs the
//! interface nothing between changes, which a timer that fired every
//! interval would not, since each message rebuilds the view.

use std::{
    path::PathBuf,
    sync::mpsc::{self as blocking, RecvTimeoutError},
    thread,
    time::Duration,
};

use futures::{Stream, StreamExt, channel::mpsc};
use itertools::Itertools;

use crate::{
    back::{Cue, Stamp, Workspace, bounded::Claims},
    survive::{self, Worker},
};

/// Longest wait for the look at one file, past which the file is skipped for
/// this look, since a stat on a mount that has gone can wait without end
const LOOK_WAIT: Duration = Duration::from_millis(250);

/// Paths that a helper thread is looking at, so that a file that does not
/// answer costs one blocked thread, however often the watch starts anew
static LOOKING: Claims<PathBuf> = Claims::new();

/// File that a cue has read, as the cue saw it
///
/// The list of these identifies a watch, so that a file read anew, which
/// changes the stamp that its cue holds, starts the next look.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Watch {
    path: PathBuf,
    seen: Option<Stamp>,
}

impl Watch {
    pub fn all<'a>(workspace: &Workspace, cues: impl IntoIterator<Item = &'a Cue>) -> Vec<Self> {
        cues.into_iter()
            .filter_map(|cue| {
                Some(Self {
                    path: workspace.path(cue)?,
                    seen: cue.seen,
                })
            })
            .unique()
            .collect()
    }

    /// Returns whether the file is not as the cue saw it.  A cue that has
    /// no stamp holds a file that was absent or could not be opened, as a
    /// failure keeps no stamp for it, so that only opening the file tells
    /// whether it has changed, as a change of permission leaves the size
    /// and the time as they were.  Every other file costs one look at its
    /// stamp.
    fn changed(&self) -> bool {
        let now = Stamp::of(&self.path);
        match self.seen {
            Some(_) => now != self.seen,
            None => now.is_some_and(|stamp| stamp.when_readable(&self.path).is_some()),
        }
    }
}

/// Returns a stream that yields once for each `every` while a file of
/// `files` is not as its cue saw it, until the stream is dropped.  A file
/// that the cue read again ends the difference, since its next watch holds
/// the new stamp.
pub fn watch(files: Vec<Watch>, every: Duration) -> impl Stream<Item = ()> {
    following(files, every, |file| {
        looked(&LOOKING, file, LOOK_WAIT, Watch::changed)
    })
}

/// Runs [`watch`] with `changed` looking at each file.  A look that panics
/// counts as no change and the thread looks again at the next interval,
/// since a thread that had gone would never wake the interface again.
pub(super) fn following(
    files: Vec<Watch>,
    every: Duration,
    changed: impl Fn(&Watch) -> bool + Send + 'static,
) -> impl Stream<Item = ()> {
    let (sender, receiver) = mpsc::unbounded();
    let (alive, dropped) = blocking::channel::<()>();
    thread::spawn(move || {
        while !sender.is_closed() {
            let differs = survive::survived(Worker::MediaFileWatch, || files.iter().any(&changed));
            if differs.unwrap_or(false) && sender.unbounded_send(()).is_err() {
                return;
            }
            // Nothing is ever sent, so that the wait lasts the interval or
            // ends with the stream, which drops `alive`
            if dropped.recv_timeout(every) != Err(RecvTimeoutError::Timeout) {
                return;
            }
        }
    });
    receiver.map(move |wake| {
        let _alive = &alive;
        wake
    })
}

/// Returns what `look` makes of `file` on a thread of its own, or no change
/// when it has not answered after `wait`, so that the other files are still
/// looked at and this one again at the next interval.  A file whose earlier
/// look has not answered is skipped with no wait.
pub(super) fn looked(
    busy: &'static Claims<PathBuf>,
    file: &Watch,
    wait: Duration,
    look: impl FnOnce(&Watch) -> bool + Send + 'static,
) -> bool {
    let seen = file.clone();
    busy.answered(file.path.clone(), wait, "file look", move || {
        survive::survived(Worker::MediaFileWatch, || look(&seen)).unwrap_or(false)
    })
    .unwrap_or(false)
}
