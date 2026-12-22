// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening the sound files that threads open

use std::{iter, sync::mpsc};

use itertools::Itertools;
use kira::sound::{FromFileError, SoundData, streaming::StreamingSoundData};

use super::{Ask, Made, Preloaded, Wanted};
use crate::{
    back::audio::{edit, sound::voice},
    survive::{self, Worker},
};

/// Sound data of an open file, which no sound is made of yet, so that a run
/// sets where in its clip it starts once it places the sound
pub(in crate::back::audio) type Opened = StreamingSoundData<FromFileError>;

/// Opens the file of `wanted`, which waits on the disk
pub(in crate::back::audio) fn opened(wanted: &Wanted) -> Result<Opened, String> {
    edit::opened(&wanted.path).map_err(crate::back::audio::reason)
}

/// Returns what `work` returns, or the reason as an internal error where it
/// panics, so that a decoder that panics on a damaged file costs that cue
/// its sound and not the thread that opens it
fn surviving<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    survive::survived(Worker::SoundPreloader, work)
        .map_err(|reason| format!("internal error: {reason}"))
        .and_then(|made| made)
}

/// Opens the file of `wanted` with `open`, which fails with the reason
/// where its decoder panics
pub(super) fn opened_by(
    wanted: &Wanted,
    open: impl Fn(&Wanted) -> Result<Opened, String>,
) -> Result<Opened, String> {
    surviving(|| open(wanted))
}

/// Makes the sound of `wanted` ready: opens its file with `open` and starts
/// its decoding from the start of its clip at `level`.  A decoder that
/// panics fails the sound with the reason.
fn made_by(
    wanted: &Wanted,
    level: f32,
    open: impl Fn(&Wanted) -> Result<Opened, String>,
) -> Result<Preloaded, String> {
    surviving(|| {
        let (sound, handle) = voice::clipped(open(wanted)?, wanted.clip, 0.0, level)
            .into_sound()
            .map_err(crate::back::audio::reason)?;
        Ok(Preloaded { sound, handle })
    })
}

/// Makes ready the sounds that `waiting` brings and sends them to `done`,
/// taking all that wait in a round and making only the last ask of each cue
/// and device, each with `open`.  A decoder that panics on a damaged file
/// costs that cue its sound and not the thread, since a thread that has
/// gone leaves every later sound to a thread of its own at GO.
pub(in crate::back::audio) fn served(
    waiting: &mpsc::Receiver<Ask>,
    done: &mpsc::Sender<Made>,
    open: impl Fn(&Wanted) -> Result<Opened, String>,
) {
    iter::from_fn(|| waiting.recv().ok()).for_each(|first| {
        let round: Vec<Ask> = iter::once(first).chain(waiting.try_iter()).collect();
        let latest: Vec<Ask> = round
            .into_iter()
            .rev()
            .unique_by(|ask| (ask.cue, ask.device.clone()))
            .collect();
        latest.into_iter().rev().for_each(|ask| {
            let sound = made_by(&ask.wanted, ask.level, &open);
            // Receiver has gone once the preloader has, as cinq ends
            let _ = done.send(((ask.cue, ask.device), ask.wanted, sound));
        });
    });
}
