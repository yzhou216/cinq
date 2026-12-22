// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Panics that a worker thread survives
//!
//! A thread that works through items from a channel dies with the first
//! item that panics, and the channel then fails every later send without a
//! word.  [`survived`] runs the work on one item, so that a panic costs that
//! item and not the thread, and says so on standard error.

#[cfg(test)]
mod tests;

use std::{
    any::Any,
    collections::BTreeSet,
    fmt,
    panic::{self, AssertUnwindSafe},
    sync::Mutex,
};

use itertools::Itertools;

use crate::{lock::lock, warn};

/// Worker whose panics cinq survives, which the sidebar and standard error
/// call by its name
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Worker {
    /// Work that the interface hands to a thread of its own
    BackgroundWork,
    /// Rounds of sending the levels of the lights
    LightOutput,
    /// Watch over the files of the cues
    MediaFileWatch,
    /// Handing of each message of a network cue to the worker of its
    /// destination, which it starts at the first message
    NetworkDispatch,
    /// Delivery of each message of a network cue to its destination
    NetworkOutput,
    /// Reading of the OSC commands that arrive
    OscListener,
    /// Decoding of a picture file
    PictureDecoder,
    /// Writing of a show to its file
    Saving,
    /// Making of sounds ready ahead of their cues
    SoundPreloader,
    /// Keeping of the unsaved changes of a show
    UnsavedChanges,
    /// Decoding of a video file
    VideoDecoder,
    /// Worker of a test, by a name of its own, so that tests that run at
    /// once keep apart from each other and from the workers of cinq
    #[cfg(test)]
    Test(&'static str),
}

/// Writes the name of the worker, as a warning tells it
impl fmt::Display for Worker {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::BackgroundWork => "background work",
            Self::LightOutput => "light output",
            Self::MediaFileWatch => "media file watch",
            Self::NetworkDispatch => "network dispatch",
            Self::NetworkOutput => "network output",
            Self::OscListener => "OSC listener",
            Self::PictureDecoder => "picture decoder",
            Self::Saving => "saving",
            Self::SoundPreloader => "sound preloader",
            Self::UnsavedChanges => "unsaved changes",
            Self::VideoDecoder => "video decoder",
            #[cfg(test)]
            Self::Test(name) => name,
        })
    }
}

/// Workers whose latest item panicked, which the sidebar tells of
///
/// A static, since a panic ends on a worker thread that has no way to the
/// interface of its own, and the sidebar asks for the set on each update.
static FAILED: Mutex<BTreeSet<Worker>> = Mutex::new(BTreeSet::new());

/// Returns what `work` returns, or the reason where it panics, which also
/// goes to standard error, once, as a warning that names `worker`.  A panic
/// also marks `worker` in [`failed`] until it next finishes an item.
pub fn survived<T>(worker: Worker, work: impl FnOnce() -> T) -> Result<T, String> {
    panic::catch_unwind(AssertUnwindSafe(work))
        .inspect(|_| {
            lock(&FAILED).remove(&worker);
        })
        .map_err(|payload| {
            lock(&FAILED).insert(worker);
            let reason = reason(payload.as_ref());
            warn::once(&format!(
                "{worker} panicked on one item and goes on: {reason}"
            ));
            reason
        })
}

/// Returns the message of a panic, which is a string unless the panic gave
/// something else
fn reason(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "no message".to_owned())
}

/// Returns the workers whose latest item panicked, in order of name
pub fn failed() -> Vec<Worker> {
    lock(&FAILED)
        .iter()
        .copied()
        .sorted_by_cached_key(Worker::to_string)
        .collect()
}
