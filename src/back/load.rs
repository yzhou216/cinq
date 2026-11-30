// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Loading the files that audio, video, and picture cues name
//!
//! [`load_each`] finds how long each file plays, or why it cannot be
//! played, without decoding it.  Reading can block on a slow drive, so the
//! interface runs it off its own thread.

#[cfg(test)]
mod tests;
mod watch;

#[cfg(test)]
use std::iter;
use std::{collections::HashMap, num::NonZero, panic, path::PathBuf, thread};

#[cfg(test)]
use iced::futures::channel::mpsc;
use iced::futures::channel::mpsc::UnboundedSender;
use itertools::Itertools;
use rayon::{
    ThreadPool, ThreadPoolBuilder,
    iter::{IndexedParallelIterator, IntoParallelIterator, ParallelIterator},
};

pub use self::watch::{Watch, watch};
use super::{Command, Cue, CueId, Kind, Media, Stamp, Workspace, audio, video};

pub struct Load {
    cue: CueId,
    file: String,
    path: PathBuf,
    kind: Kind,
    /// Stamp that the file had when the cue last read it
    seen: Option<Stamp>,
}

impl Load {
    pub fn all<'a>(workspace: &Workspace, cues: impl IntoIterator<Item = &'a Cue>) -> Vec<Self> {
        cues.into_iter()
            .filter_map(|cue| {
                Some(Self {
                    cue: cue.id,
                    file: cue.file.clone(),
                    path: workspace.path(cue)?,
                    kind: cue.kind,
                    seen: cue.seen,
                })
            })
            .collect()
    }

    /// Returns whether the file has to be read, given the stamp that it has
    /// now.  A file that has changed or gone is read again, while one that
    /// stayed as it was keeps what reading it found, a failure that playing
    /// found included.
    fn stale(&self, now: Option<Stamp>) -> bool {
        now.is_none() || self.seen != now
    }
}

/// Threads that read files at once for each processor.  Reading waits on
/// drives, not on the processor, and each file that hangs holds its thread
/// for good, so that more threads than processors keep the other files
/// reading.
const READERS_PER_PROCESSOR: usize = 4;

/// Reads the files of `loads` that no cue has read, or that have changed or
/// gone since, and sends the commands that record what reading found, one
/// message for each file as soon as the file is read, until every file is
/// done.  A show whose files stay as they are costs one look at the stamp
/// of each.  Each distinct file is read once for each kind of cue that
/// plays it, in parallel, which shortens opening a large show whose files
/// are not cached yet.  A file that is slow to read, or never read, holds
/// back only the cues that name it.
pub fn load_each(loads: Vec<Load>, sender: UnboundedSender<Vec<Command>>) {
    let files: Vec<(PathBuf, Vec<Load>)> = loads
        .into_iter()
        .into_group_map_by(|load| load.path.clone())
        .into_iter()
        .collect();
    match readers(files.len()) {
        // One file for each piece of work, as a file that hangs would hold
        // back the files after it in the same piece
        Some(pool) => pool.install(|| {
            files
                .into_par_iter()
                .with_max_len(1)
                .for_each_with(sender, |sender, file| load_path(sender, file));
        }),
        None => files.into_iter().for_each(|file| load_path(&sender, file)),
    }
}

/// Reads every file of `loads` on this thread and returns the commands
/// that record what reading found, in the order of the cues
#[cfg(test)]
pub fn load_files(loads: Vec<Load>) -> Vec<Command> {
    let (sender, mut receiver) = mpsc::unbounded();
    load_each(loads, sender);
    iter::from_fn(|| receiver.try_recv().ok())
        .flatten()
        .sorted_by_key(|command| match command {
            Command::Loaded { cue, .. } => cue.0,
            _ => 0,
        })
        .collect()
}

/// Returns the threads that read `files` files, no more than there are
/// files, or none where the system starts no more, which leaves the reading
/// to the thread that asks
fn readers(files: usize) -> Option<ThreadPool> {
    let cap = thread::available_parallelism().map_or(1, NonZero::get) * READERS_PER_PROCESSOR;
    // Zero threads would mean the default count for rayon
    ThreadPoolBuilder::new()
        .num_threads(files.clamp(1, cap))
        .build()
        .ok()
}

/// Reads the file at `path` for the cues that name it, if any of them has
/// to read it, and sends what reading found
fn load_path(sender: &UnboundedSender<Vec<Command>>, (path, loads): (PathBuf, Vec<Load>)) {
    let now = Stamp::of(&path);
    let stale: Vec<Load> = loads.into_iter().filter(|load| load.stale(now)).collect();
    let found: HashMap<Kind, Media> = stale
        .iter()
        .map(|load| load.kind)
        .unique()
        .map(|kind| (kind, probe(&(path.clone(), kind))))
        .collect();
    let commands: Vec<Command> = stale
        .into_iter()
        .map(|load| {
            let media = found[&load.kind].clone();
            let seen = now.and_then(|stamp| match media {
                Media::Failed(_) => stamp.when_readable(&path),
                _ => Some(stamp),
            });
            Command::Loaded {
                media,
                seen,
                cue: load.cue,
                file: load.file,
            }
        })
        .collect();
    if !commands.is_empty() {
        // Receiver has gone only when the program is closing
        let _ = sender.unbounded_send(commands);
    }
}

/// Reads how long a file plays for the kind of cue that plays it, and how
/// long its sound plays, or why it cannot be played.  A reader that panics
/// counts as one that cannot read the file, since the panic would end the
/// load of every file of the show, and the interface would wait for it for
/// good.  kira and symphonia panic on a WAV whose sample rate is 0, which
/// this turns into a file that cannot be read.
fn probe(file: &(PathBuf, Kind)) -> Media {
    panic::catch_unwind(|| read(file))
        .unwrap_or_else(|_| Media::Failed("cannot be read".to_owned()))
}

/// Reads the file for [`probe`].  The sound track of a video file has to
/// play as well, since the cue plays it along with the picture, while a
/// video file without one plays its picture alone.
fn read((path, kind): &(PathBuf, Kind)) -> Media {
    let loaded = match kind {
        Kind::Video => video::probe(path).and_then(|(duration, sound)| {
            let sound = sound
                .then(|| audio::probe(path))
                .transpose()
                .map_err(|reason| video_sound_reason(&reason))?;
            Ok((duration, sound))
        }),
        Kind::Picture => video::probe_still(path).map(|()| (0.0, None)),
        _ => audio::probe(path).map(|probed| (probed.duration, Some(probed))),
    };
    match loaded {
        Ok((duration, sound)) => Media::Loaded {
            duration,
            sound: sound.map(|probed| probed.duration),
            ahead: sound.map_or(0.0, |probed| probed.ahead),
        },
        Err(reason) => Media::Failed(reason),
    }
}

/// Tells why the sound track of a video file cannot play.  A video that
/// opened is no file of the wrong kind, so the reason of a file that no
/// decoder of sound reads gets words that blame the track.
fn video_sound_reason(reason: &str) -> String {
    match reason {
        audio::NOT_SOUND => "its sound is in a format that cinq cannot play".to_owned(),
        _ => format!("its sound cannot play: {reason}"),
    }
}
