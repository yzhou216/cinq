// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ways for tests to make a voice and to look inside one

use std::path::Path;

use kira::sound::{
    FromFileError, PlaybackState,
    streaming::{StreamingSoundData, StreamingSoundHandle},
};

use super::{
    Voice,
    place::{Play, Target, circles, clipped, each, placed},
};
use crate::back::{
    Active, Clip,
    audio::{reason, sound::preload::Opened},
};

impl Voice {
    /// Opens the file of a run on each target and starts its sound at the
    /// level of the run, as far into its clip as the run has played.  This
    /// waits on the disk, which is why only a test uses it.
    pub(in crate::back::audio) fn open(
        targets: Vec<Target<'_>>,
        file: &Path,
        active: &Active,
        clip: Clip,
    ) -> Result<Self, String> {
        let from_file = |file: &Path| StreamingSoundData::from_file(file).map_err(reason);
        Self::open_by(targets, file, from_file, active, clip)
    }

    /// Opens the file as [`Voice::open`] does, with `make`, which a test
    /// replaces with one that it can wait on
    pub(in crate::back::audio) fn open_by(
        mut targets: Vec<Target<'_>>,
        file: &Path,
        make: impl Fn(&Path) -> Result<Opened, String>,
        active: &Active,
        clip: Clip,
    ) -> Result<Self, String> {
        let plays = each(&mut targets, |target| {
            let data = clipped(make(file)?, clip, active.played(), active.level);
            placed(target, data).map(Some)
        })?;
        Ok(Self::with(plays, active, circles(clip, active.played())))
    }

    /// Returns the voice of a sound that plays in a manager of its own, on
    /// no mixer, so that a test can move it on by hand
    pub(in crate::back::audio) fn of(
        sound: StreamingSoundHandle<FromFileError>,
        active: &Active,
    ) -> Self {
        let looped = active
            .sound()
            .is_some_and(|clip| circles(clip, active.played()));
        Self::with(vec![Play { sound, place: None }], active, looped)
    }

    pub(in crate::back::audio) fn looped(&self) -> bool {
        self.looped
    }

    /// Returns where in its file the last sound is, which is the one that the
    /// run started latest
    pub(in crate::back::audio) fn position(&self) -> Option<f64> {
        self.plays.last().map(|play| play.sound.position())
    }

    /// Returns what the last sound does, which is the one that the run
    /// started latest
    pub(in crate::back::audio) fn state(&self) -> Option<PlaybackState> {
        self.plays.last().map(|play| play.sound.state())
    }

    /// Returns where in its file each sound is, in the order of the devices
    pub(in crate::back::audio) fn positions(&self) -> Vec<f64> {
        self.plays
            .iter()
            .map(|play| play.sound.position())
            .collect()
    }
}
