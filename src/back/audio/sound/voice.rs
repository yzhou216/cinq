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

use super::mixer::Mixers;
use crate::back::{Active, Clip, audio::patch::Key};
use place::{Play, circles};
pub(in crate::back::audio) use place::{Target, clipped};
#[cfg(test)]
use place::{each, placed};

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

    /// Opens the file of a run on each target and starts its sound at the
    /// level of the run, as far into its clip as the run has played.  This
    /// waits on the disk, so that only a test uses it.
    #[cfg(test)]
    pub(in crate::back::audio) fn open(
        mut targets: Vec<Target<'_>>,
        file: &std::path::Path,
        active: &Active,
        clip: Clip,
    ) -> Result<Self, String> {
        use kira::sound::streaming::StreamingSoundData;

        let plays = each(&mut targets, |target| {
            let data = StreamingSoundData::from_file(file).map_err(crate::back::audio::reason)?;
            let data = clipped(data, clip, active.played(), active.level);
            placed(target, data).map(Some)
        })?;
        Ok(Self::with(plays, active, circles(clip, active.played())))
    }

    #[cfg(test)]
    pub(in crate::back::audio) fn of(
        sound: kira::sound::streaming::StreamingSoundHandle<kira::sound::FromFileError>,
        active: &Active,
    ) -> Self {
        let looped = active
            .sound()
            .is_some_and(|clip| circles(clip, active.played()));
        Self::with(vec![Play { sound, place: None }], active, looped)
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

    #[cfg(test)]
    pub(in crate::back::audio) fn looped(&self) -> bool {
        self.looped
    }

    /// Returns where in its file the last sound is, which is the one that the
    /// run started latest
    #[cfg(test)]
    pub(in crate::back::audio) fn position(&self) -> Option<f64> {
        self.plays.last().map(|play| play.sound.position())
    }

    /// Returns where in its file each sound is, in the order of the devices
    #[cfg(test)]
    pub(in crate::back::audio) fn positions(&self) -> Vec<f64> {
        self.plays
            .iter()
            .map(|play| play.sound.position())
            .collect()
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
