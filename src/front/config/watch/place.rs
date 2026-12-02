// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Choosing the directories that the watch holds, and the paths that count as
//! the configuration file

use std::{
    fs, iter,
    path::{Path, PathBuf},
};

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher as _, WatcherKind};

/// Returns the paths that changes to `file` can come by: its own, the
/// one past every symbolic link of the first of `watched`, the directory on
/// the way to it, which is how `FSEvents` on Darwin reports them, and the
/// file that it links to, which an edit changes without touching the link
pub(super) fn names(file: &Path, watched: &[PathBuf]) -> Vec<PathBuf> {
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
/// it does, changes nothing.  A watch that failed, or one that lost events
/// and asks for a rescan, may have missed a change, so each counts as
/// touching the file.
pub(super) fn touches(burst: &[notify::Result<Event>], names: &[PathBuf]) -> bool {
    burst.iter().any(|result| match result {
        Ok(event) => {
            event.need_rescan()
                || (!event.kind.is_access()
                    && event
                        .paths
                        .iter()
                        .any(|path| names.iter().any(|name| name.starts_with(path))))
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
pub(super) fn rewatch(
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
pub(super) fn watch_nearest(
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
