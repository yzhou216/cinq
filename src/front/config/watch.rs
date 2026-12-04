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
mod place;
#[cfg(test)]
mod tests;

use std::{
    iter,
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
use notify::{Event, RecommendedWatcher, Watcher as _};

use super::{Config, Problem, Rewriter, load};
use errors::warner;
pub use errors::{Errors, guard, restore};
use place::{names, rewatch, touches};

/// Time that changes must settle for before the file is read again, which
/// lets an editor finish saving
const SETTLE: Duration = Duration::from_millis(200);

/// Events of one burst of changes, or the failure that cut it short
type Burst = Vec<notify::Result<Event>>;

/// Returns the configuration that `file` holds once the watch is in place,
/// so that no change made before goes unseen, and again after each change
/// to the file, and hands each to the thread that writes out its problems
/// to `errors`.  A change to the file formats it first, under the lock of
/// `rewriter`.  When the file cannot be watched, the configuration comes
/// once more, with a problem that tells why the changes do not apply.
pub fn watch(file: PathBuf, rewriter: Rewriter, errors: Errors) -> impl Stream<Item = Config> {
    let warnings = warner(errors);
    stream::channel(1, async move |mut output| {
        if let Err(error) = follow(&file, &rewriter, &mut output).await
            && let Some(config) = loaded(&file).await
        {
            let problem = format!("is not watched, so changes apply after a restart: {error}");
            let problems = [config.problems, vec![Problem::new(problem)]].concat();
            // Stream has gone, and with it the one who reads
            let _ = output.send(Config { problems, ..config }).await;
        }
    })
    .inspect(move |config| {
        // Thread lives as long as the way to it, so that sending cannot fail
        let _ = warnings.send(config.clone());
    })
}

/// Runs `work` on a thread of its own, since each step asks the file system,
/// which can wait on a mount that stalls.  Nothing comes back once the watch
/// has gone.
async fn off_executor<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (sender, receiver) = oneshot::channel();
    thread::spawn(move || {
        // Receiver has gone only when the watch has
        let _ = sender.send(work());
    });
    receiver.await.ok()
}

/// Reads the file as it is, which the start of the watch leaves alone
async fn loaded(file: &Path) -> Option<Config> {
    let file = file.to_owned();
    off_executor(move || load(Some(&file))).await
}

/// Formats the file, as a change calls for, and reads it
async fn reloaded(file: &Path, rewriter: &Rewriter) -> Option<Config> {
    let (file, rewriter) = (file.to_owned(), rewriter.clone());
    off_executor(move || {
        format::reformat(&rewriter, &file);
        load(Some(&file))
    })
    .await
}

/// Puts the watch in place off the executor and hands the watcher back with
/// the directories now watched and the names that changes to `file` come by.
async fn prepared(
    mut watcher: RecommendedWatcher,
    watched: Vec<PathBuf>,
    file: PathBuf,
) -> Option<(
    RecommendedWatcher,
    notify::Result<(Vec<PathBuf>, Vec<PathBuf>)>,
)> {
    off_executor(move || {
        let ready = rewatch(&mut watcher, &watched, &file).map(|watched| {
            let names = names(&file, &watched);
            (watched, names)
        });
        (watcher, ready)
    })
    .await
}

async fn follow(
    file: &Path,
    rewriter: &Rewriter,
    output: &mut mpsc::Sender<Config>,
) -> notify::Result<()> {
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
        let reading = if changed {
            reloaded(file, rewriter).await
        } else {
            loaded(file).await
        };
        if let Some(config) = reading {
            // Stream has gone, and the next wait ends the loop at once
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
