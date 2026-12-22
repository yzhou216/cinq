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

mod watched;

use std::{
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self as blocking, RecvTimeoutError},
    },
    thread,
    time::Duration,
};

use futures::{Stream, StreamExt, channel::mpsc};
use itertools::Itertools;

use crate::{
    back::{Cue, Stamp, Workspace, bounded::Claims},
    survive::{self, Worker},
};
pub use watched::Watched;

/// Wait for the look at one file, of which a look that does not answer
/// costs at least one and at most two before the file is skipped for this
/// look, since a stat on a mount that has gone can wait without end
const LOOK_WAIT: Duration = Duration::from_millis(250);

/// Paths whose look has not answered, each of which holds a helper thread,
/// so that a file that does not answer costs one blocked thread, however
/// often the watch starts anew
static LOOKING: Claims<PathBuf> = Claims::new();

/// File that a cue has read, as the cue saw it
///
/// Another list of these starts another watch, so that a file read anew,
/// which changes the stamp that its cue holds, starts the next look.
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

    fn path(&self) -> &PathBuf {
        &self.path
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
pub fn watch(files: Arc<[Watch]>, every: Duration) -> impl Stream<Item = ()> {
    following(files, every, |files| {
        looked(&LOOKING, files, LOOK_WAIT, Watch::changed)
    })
}

/// Runs [`watch`] with `pass` telling at each interval whether a file
/// differs.  A pass that panics counts as no change and the thread looks
/// again at the next interval, since a thread that had gone would never
/// wake the interface again.
pub(super) fn following(
    files: Arc<[Watch]>,
    every: Duration,
    pass: impl Fn(&Arc<[Watch]>) -> bool + Send + 'static,
) -> impl Stream<Item = ()> {
    let (sender, receiver) = mpsc::unbounded();
    let (alive, dropped) = blocking::channel::<()>();
    thread::spawn(move || {
        while !sender.is_closed() {
            let differs = survive::survived(Worker::MediaFileWatch, || pass(&files));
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

/// Returns whether `look` finds one of `files` not as its cue saw it,
/// looking at them in order on one helper thread.  A file whose look has
/// not answered after `wait` counts as no change, and another thread looks
/// at the files after it in the same pass, so that a file that hangs costs
/// one wait and hides no change of another.  A file whose earlier look has
/// not answered is skipped with no wait, and a look that panics counts as
/// no change.
pub(super) fn looked(
    busy: &'static Claims<PathBuf>,
    files: &Arc<[Watch]>,
    wait: Duration,
    look: impl Fn(&Watch) -> bool + Send + Sync + 'static,
) -> bool {
    busy.any(files, Watch::path, wait, "file look", move |file| {
        survive::survived(Worker::MediaFileWatch, || look(file)).unwrap_or(false)
    })
}
