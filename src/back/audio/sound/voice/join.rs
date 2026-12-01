// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sounds that start a run, or join it on a device, once they are ready or
//! a thread has opened their files

use std::time::Duration;

use kira::Tween;

use super::{
    Voice,
    place::{Play, Target, clipped, each, placed},
};
use crate::back::{
    Active, Clip,
    audio::sound::preload::{Preloader, Taken, Wanted},
};

/// Returns the sound that `taken` brings, placed on `target` at the level
/// of the run, `played` seconds into `clip`, or none where the sound is not
/// there yet.  A sound made ready starts at the start of its clip.
fn placed_from(
    target: &mut Target<'_>,
    taken: Taken,
    (clip, played): (Clip, f64),
    level: f32,
) -> Result<Option<Play>, String> {
    let play = match taken {
        Taken::Ready(sound) => placed(target, sound),
        Taken::Opened(data) => placed(target, clipped(data, clip, played, level)),
        Taken::Failed(reason) => return Err(reason),
        Taken::Waiting => return Ok(None),
    };
    play.map(|mut play| {
        let now = Tween {
            duration: Duration::ZERO,
            ..Tween::default()
        };
        play.sound.set_volume(level, now);
        Some(play)
    })
}

impl Voice {
    /// Starts the sound of a run on each of `targets` that has one ready,
    /// or whose file a thread has opened, at the level that the run has now,
    /// and returns none while there is none.  Every sound starts from the
    /// start of its clip, so that the devices play together; the clock of
    /// the run follows the first.  A sound starts late by what the clock has
    /// played of the run since: kira keeps what it has decoded ahead when a
    /// playing sound seeks, so seeking would play the start twice.  The
    /// devices whose sounds are not there join as their files open, as
    /// [`Voice::joined`] tells.  Returns why a sound cannot start, as when a
    /// mixer has more to do than it can take.
    pub(in crate::back::audio) fn started(
        mut targets: Vec<Target<'_>>,
        preloader: &mut Preloader,
        wanted: &Wanted,
        active: &Active,
    ) -> Result<Option<Self>, String> {
        let plays = each(&mut targets, |target| {
            let taken = preloader.for_go((active.id, active.run), &target.key, wanted);
            placed_from(target, taken, (wanted.clip, 0.0), active.level)
        })?;
        // The sounds have the loop of their clip, whether or not the clip
        // has been let go on since
        Ok((!plays.is_empty()).then(|| Self::with(plays, active, wanted.clip.looping.is_some())))
    }

    /// Starts the run on `targets` as well, where a thread has opened the
    /// file for a device, from where the first sound of the run has played
    /// to at this sync, in the pause state of its other sounds.  A device
    /// whose file is still opening joins on a later sync, and opening it
    /// waits for nothing.  The sound takes its start position as it is
    /// placed, so that it plays in step with the others, however long the
    /// file took to open.  Where a sound cannot start, returns the reason
    /// with the voice as it was, for the caller to stop.
    pub(in crate::back::audio) fn joined(
        self,
        mut targets: Vec<Target<'_>>,
        preloader: &mut Preloader,
        wanted: &Wanted,
        active: &Active,
    ) -> Result<Self, (String, Self)> {
        let reached = self.reached(active);
        let started = match each(&mut targets, |target| {
            let taken = preloader.for_join((active.id, active.run), &target.key, wanted);
            placed_from(target, taken, (wanted.clip, reached), active.level)
                .map(|play| play.map(|play| self.settled(play)))
        }) {
            Ok(started) => started,
            Err(reason) => return Err((reason, self)),
        };
        Ok(Self {
            plays: self.plays.into_iter().chain(started).collect(),
            ..self
        })
    }

    /// Returns `play`, which a thread opened a moment ago, in the state of
    /// the other sounds of the voice: paused as they are, and with no loop
    /// where they have none, since the run may have reached the last pass of
    /// its loop in the meantime
    fn settled(&self, mut play: Play) -> Play {
        if self.paused {
            play.sound.pause(Tween::default());
        }
        if !self.looped {
            play.sound.set_loop_region(None);
        }
        play
    }
}
