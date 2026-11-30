// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Watching the configuration file, so that the keys follow it while the
//! program runs
//!
//! Editors often save a file by writing another and renaming it over the
//! first, which ends any watch on the file itself, so the watcher watches
//! the directory that holds the file instead.  While that directory is
//! missing, it watches the nearest one above that exists, so that making
//! the directories and then the file comes through as well.  Each burst of
//! changes reads the file once, after it settles, and formats it first, as
//! [`format`](mod@format) tells, and each reading writes out the problems
//! with the file, which go to standard error in the program, as [`errors`]
//! tells.
//!
//! The watch waits for changes on iced's executor, whose workers keep the
//! clock ticking, and leaves the file system and writing to threads: each
//! putting of the watch in place and each reading of the file runs on a
//! thread of its own, and a thread of the watch's own writes out the
//! problems, since a write to standard error can wait without end, as it
//! does while a terminal is paused with Control+s.

mod errors;
mod format;
#[cfg(test)]
mod tests;

use std::{
    fs, iter,
    path::{Path, PathBuf},
    sync::mpsc as blocking,
    thread,
    time::Duration,
};

use iced::{
    futures::{
        SinkExt, Stream, StreamExt,
        channel::{mpsc, oneshot},
        future,
    },
    stream,
};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher as _, WatcherKind};

use super::{Config, Problem, load};
use errors::warner;
pub use errors::{Errors, guard, restore};

/// Time that changes must settle for before the file is read again, which
/// lets an editor finish saving
const SETTLE: Duration = Duration::from_millis(200);

/// Events of one burst of changes, or the failure that cut it short
type Burst = Vec<notify::Result<Event>>;

/// Returns the configuration that `file` holds once the watch is in place,
/// so that no change made before goes unseen, and again after each change
/// to the file, and hands each to the thread that writes out its problems
/// to `errors`.  When the file cannot be watched, the configuration comes
/// once more, with a problem that tells why the changes do not apply.
pub fn watch(file: PathBuf, errors: Errors) -> impl Stream<Item = Config> {
    let warnings = warner(errors);
    stream::channel(1, async move |mut output| {
        if let Err(error) = follow(&file, &mut output).await
            && let Some(config) = loaded(&file, false).await
        {
            let problem = format!("is not watched, so changes apply after a restart: {error}");
            let problems = [config.problems, vec![Problem::new(problem)]].concat();
            let _ = output.send(Config { problems, ..config }).await;
        }
    })
    .inspect(move |config| {
        // Thread lives as long as the way to it, so that sending cannot fail
        let _ = warnings.send(config.clone());
    })
}

async fn loaded(file: &Path, changed: bool) -> Option<Config> {
    let (sender, receiver) = oneshot::channel();
    let file = file.to_owned();
    thread::spawn(move || {
        if changed {
            format::reformat(&file);
        }
        // Receiver has gone only when the watch has
        let _ = sender.send(load(Some(&file)));
    });
    receiver.await.ok()
}

/// Puts the watch in place on a thread of its own, since each step asks the
/// file system, which can wait on a mount that stalls, and hands the
/// watcher back with the directories now watched and the names that changes
/// to `file` come by.  Nothing comes back once the watch has gone.
async fn prepared(
    mut watcher: RecommendedWatcher,
    watched: Vec<PathBuf>,
    file: PathBuf,
) -> Option<(
    RecommendedWatcher,
    notify::Result<(Vec<PathBuf>, Vec<PathBuf>)>,
)> {
    let (sender, receiver) = oneshot::channel();
    thread::spawn(move || {
        let ready = rewatch(&mut watcher, &watched, &file).map(|watched| {
            let names = names(&file, &watched);
            (watched, names)
        });
        // Receiver has gone only when the watch has
        let _ = sender.send((watcher, ready));
    });
    receiver.await.ok()
}

async fn follow(file: &Path, output: &mut mpsc::Sender<Config>) -> notify::Result<()> {
    let (sender, mut events) = mpsc::unbounded();
    let (raw, incoming) = blocking::channel();
    let mut watcher = RecommendedWatcher::new(raw, notify::Config::default())?;
    thread::spawn(move || {
        // Channel closes only once the stream has gone
        let _ =
            iter::from_fn(|| settled(&incoming)).try_for_each(|burst| sender.unbounded_send(burst));
    });
    let mut watched = Vec::new();
    // First reading follows the start, which leaves the file as it was
    let mut changed = false;
    loop {
        let Some((back, ready)) = prepared(watcher, watched, file.to_owned()).await else {
            return Ok(());
        };
        watcher = back;
        let names;
        (watched, names) = ready?;
        if let Some(config) = loaded(file, changed).await {
            let _ = output.send(config).await;
        }
        let touched = (&mut events)
            .any(|burst| future::ready(touches(&burst, &names)))
            .await;
        if !touched {
            return Ok(());
        }
        changed = true;
    }
}

/// Waits for a first event, then for the changes to go quiet for [`SETTLE`],
/// and returns all that came, or none once the watcher has gone.  The events
/// are not merged, since a directory made and removed in one burst, which
/// `FSEvents` on Darwin reports for one removed shortly after it was made,
/// must still count as touched.
fn settled(incoming: &blocking::Receiver<notify::Result<Event>>) -> Option<Burst> {
    let first = incoming.recv().ok()?;
    Some(
        iter::once(first)
            .chain(iter::from_fn(|| incoming.recv_timeout(SETTLE).ok()))
            .collect(),
    )
}

/// Returns the paths that changes to `file` can come by: its own, the
/// one past every symbolic link of the first of `watched`, the directory on
/// the way to it, which is how `FSEvents` on Darwin reports them, and the
/// file that it links to, which an edit changes without touching the link
fn names(file: &Path, watched: &[PathBuf]) -> Vec<PathBuf> {
    let real = watched.first().and_then(|directory| {
        let rest = file.strip_prefix(directory).ok()?;
        directory.canonicalize().ok().map(|real| real.join(rest))
    });
    iter::once(file.to_owned())
        .chain(real)
        .chain(file.canonicalize().ok())
        .collect()
}

/// Returns whether a burst of changes touches the file that goes by
/// `names`, or a directory on the way to it.  Opening a file, which reading
/// it does, changes nothing.  A watch that failed may have missed a change,
/// so it counts as touching the file.
fn touches(burst: &[notify::Result<Event>], names: &[PathBuf]) -> bool {
    burst.iter().any(|result| match result {
        Ok(event) => {
            !event.kind.is_access()
                && event
                    .paths
                    .iter()
                    .any(|path| names.iter().any(|name| name.starts_with(path)))
        }
        Err(_) => true,
    })
}

/// Watches the nearest directory on the way to `file` in place of the
/// directories `watched`, and with kqueue the file itself as well, which an
/// editor may write in place, and returns the directories now watched, the
/// nearest first, or why no directory can be watched.  A file that is a
/// symbolic link has the directory of its target watched too, where its
/// edits show up, and on Darwin the directory above the nearest one, which
/// tells of its removal.  The watch goes in anew even when the directory is
/// the same, since a directory that was deleted and made again takes its old
/// watch with it.
fn rewatch(
    watcher: &mut RecommendedWatcher,
    watched: &[PathBuf],
    file: &Path,
) -> notify::Result<Vec<PathBuf>> {
    // Directory that has gone took its watch with it, so a failure is moot
    watched.iter().for_each(|directory| {
        let _ = watcher.unwatch(directory);
    });
    let directory = watch_nearest(file, |directory| {
        watcher.watch(directory, RecursiveMode::NonRecursive)
    })?;
    if RecommendedWatcher::kind() == WatcherKind::Kqueue {
        // kqueue tells of a directory only the entries that come and go, and
        // not of a file in it written in place.  A file that is missing, or
        // that another has replaced, comes and goes through the watch on its
        // directory, so a failure is moot.
        let _ = watcher.unwatch(file);
        let _ = watcher.watch(file, RecursiveMode::NonRecursive);
    }
    // FSEvents tells of the removal of a watched directory, or of the one that
    // holds it, only through the directory above, so that one is watched too.
    // A failure is moot, as the watch is then as it was.  Only one level is
    // watched, so the removal of a grandparent goes unseen, as raw FSEvents
    // never reports the removal of a parent of the watched directory.
    let above = directory
        .as_deref()
        .and_then(Path::parent)
        .filter(|_| RecommendedWatcher::kind() == WatcherKind::Fsevent)
        .filter(|above| watcher.watch(above, RecursiveMode::NonRecursive).is_ok())
        .map(Path::to_owned);
    let target = link_directory(file)
        .filter(|target| watcher.watch(target, RecursiveMode::NonRecursive).is_ok());
    Ok(directory.into_iter().chain(above).chain(target).collect())
}

/// Returns the directory of the file that `file` links to, or none when
/// `file` is not a symbolic link to a file that may be written.  A target
/// that no one may write, as one in the Nix store, changes only as its link
/// does, and its directory can be one that changes all the time.
fn link_directory(file: &Path) -> Option<PathBuf> {
    let is_link = fs::symlink_metadata(file).ok()?.is_symlink();
    let target = file.canonicalize().ok()?;
    let writable = !fs::metadata(&target).ok()?.permissions().readonly();
    target
        .parent()
        .filter(|_| is_link && writable)
        .map(Path::to_owned)
}

/// Calls `add` on the nearest directory on the way to `file` that exists,
/// and returns it once watched.  A directory can go between the check that
/// it exists and the watch, with no event to tell of it, so a watch that
/// fails on a directory gone by then falls back to the next one up, while
/// any other failure is an error.
fn watch_nearest(
    file: &Path,
    mut add: impl FnMut(&Path) -> notify::Result<()>,
) -> notify::Result<Option<PathBuf>> {
    file.ancestors()
        .skip(1)
        .filter(|directory| directory.is_dir())
        .find_map(|directory| match add(directory) {
            Err(_) if !directory.is_dir() => None,
            result => Some(result.map(|()| directory.to_owned())),
        })
        .transpose()
}
