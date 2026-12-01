// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Starting the sound of a run on the devices that it plays on

use itertools::Itertools;

use crate::back::{
    Active, Clip, Problem,
    audio::{
        patch::{Gains, Key},
        sound::{
            mixer::Mixers,
            preload::{Preloader, Wanted},
            voice::{Target, Voice},
        },
    },
};

/// Starts the sound of a run on the devices that `gains` name, from the
/// sound that `preloader` made ready for each where there is one, and
/// returns none while threads open the files of those that were not made
/// ready, since opening them here could wait on the disk, and GO may never
/// wait.  The sounds that are ready start together in this sync, and the
/// devices whose files are still opening join as they open.  A run that
/// starts again, on other devices, has no sound to take, since the sounds
/// made ready wait at the start of their clips and are for the next GO of
/// its cue, so it has no sound until its devices join.
pub(super) fn started(
    mixers: &mut Mixers,
    gains: &[(Key, Gains)],
    preloader: Option<&mut Preloader>,
    wanted: Option<&Wanted>,
    active: &Active,
    clip: Clip,
) -> Result<Option<Voice>, String> {
    let wanted = wanted.ok_or_else(|| Problem::NoFile.to_string())?;
    let targets = targets(mixers, gains);
    // With no device to play on, the sounds made ready stay for the devices
    // that come to play the run
    let Some(preloader) = preloader.filter(|_| !targets.is_empty()) else {
        return Ok(Some(Voice::empty(active, clip)));
    };
    Voice::started(targets, preloader, wanted, active)
}

/// Returns the mixer of each device that `gains` name, in their order,
/// leaving out those that could not open
pub(super) fn targets<'a>(mixers: &'a mut Mixers, gains: &[(Key, Gains)]) -> Vec<Target<'a>> {
    mixers
        .iter_mut()
        .filter_map(|(key, mixer)| {
            let order = gains.iter().position(|(wanted, _)| wanted == key)?;
            let target = Target {
                key: key.clone(),
                mixer: mixer.as_mut().ok()?,
                gains: gains[order].1.clone(),
            };
            Some((order, target))
        })
        .sorted_by_key(|(order, _)| *order)
        .map(|(_, target)| target)
        .collect()
}
