// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sound of one run of an audio or video cue
//!
//! The run plays once on each device that its outputs are on.  Its clock
//! follows the sound on the first device that it started on.  Sounds on two
//! devices keep the clocks of their devices, which drift apart unless the
//! devices share a clock.

mod follow;
mod hearing;
mod join;
mod place;
#[cfg(test)]
mod testing;

use super::mixer::Mixers;
use crate::back::{Active, Clip, audio::patch::Key};
use place::{Play, circles};
pub(in crate::back::audio) use place::{Target, clipped};

pub(in crate::back::audio) struct Voice {
    pub(super) run: u32,
    /// Sound of the run on each device that it plays on
    plays: Vec<Play>,
    /// Level last sent to the sounds
    level: f32,
    /// Pause state last sent to the sounds
    paused: bool,
    /// Whether the sounds may still have the loop of their clip, which
    /// [`Voice::followed`] takes away once
    looped: bool,
}

impl Voice {
    /// Returns the voice of a run that plays on no device yet, whose sounds
    /// [`Voice::joined`] starts as threads open their files, as it does for
    /// a run that starts again or has no device to play on
    pub(in crate::back::audio) fn empty(active: &Active, clip: Clip) -> Self {
        Self::with(Vec::new(), active, circles(clip, active.played()))
    }

    fn with(plays: Vec<Play>, active: &Active, looped: bool) -> Self {
        Self {
            run: active.run,
            plays,
            level: active.level,
            paused: false,
            looped,
        }
    }

    /// Returns the devices that the run plays on, in order
    pub(in crate::back::audio) fn keys(&self) -> Vec<&Key> {
        self.plays
            .iter()
            .filter_map(|play| play.place.as_ref().map(|place| &place.key))
            .collect()
    }

    /// Stops the sounds on the devices that `keep` refuses, and leaves the
    /// run playing on the others unbroken
    pub(in crate::back::audio) fn retained(
        self,
        keep: impl Fn(&Key) -> bool,
        mixers: &mut Mixers,
    ) -> Self {
        let (stay, leave): (Vec<_>, Vec<_>) = self
            .plays
            .into_iter()
            .partition(|play| play.place.as_ref().is_none_or(|place| keep(&place.key)));
        Self {
            plays: leave,
            ..self
        }
        .stop(mixers);
        Self {
            plays: stay,
            ..self
        }
    }

    /// Returns whether no sound of the run plays
    pub(in crate::back::audio) fn is_empty(&self) -> bool {
        self.plays.is_empty()
    }

    /// Stops the sounds, which their mixers fade out as quickly as kira's
    /// default fade, short enough to sound immediate and long enough to
    /// avoid a click
    pub(in crate::back::audio) fn stop(self, mixers: &mut Mixers) {
        self.plays
            .into_iter()
            .filter_map(|play| play.place)
            .for_each(|place| {
                if let Some(Ok(mixer)) = mixers.get_mut(&place.key) {
                    mixer.remove(place.id);
                }
            });
    }
}
