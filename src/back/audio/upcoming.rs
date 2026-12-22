// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sounds that runs may start soon, which a thread makes ready

use itertools::Itertools;

use super::{
    patch::Key,
    sound::preload::{Ask, Wanted},
};
use crate::back::{Cue, Workspace, cue::widen};

impl super::Audio {
    /// Returns the devices that `cue` sends to, which are open or may open,
    /// whose sounds a run starts together.  A device that has failed has
    /// none made ready, but one that reopens keeps its sound.
    fn devices_of(&self, workspace: &Workspace, cue: &Cue) -> Vec<Key> {
        let sends = workspace.sends(cue);
        self.patch
            .outputs()
            .iter()
            .filter(|patched| sends.contains_key(&patched.id))
            .map(|patched| patched.key.clone())
            .unique()
            .filter(|key| !matches!(self.mixers.get(key), Some(Err(_))))
            .collect()
    }

    /// Returns the sounds that runs may start within `ahead` seconds, of
    /// those fired and of `next`, one for each device that a cue plays on
    pub(super) fn upcoming_on(
        &self,
        workspace: &Workspace,
        next: &[(&Cue, f64)],
        ahead: f64,
    ) -> Vec<Ask> {
        upcoming(workspace, next, ahead, |cue| {
            self.devices_of(workspace, cue)
        })
    }
}

/// Returns the sounds that runs may start within `ahead` seconds, one for
/// each of the `devices` of a cue: first those of the runs that GO has fired
/// and that have yet to sound, which start soonest, then those of `next`,
/// the cues that start cues that have yet to act will fire, and those of the
/// next GO of each list, through its start cues as well, as
/// [`Workspace::ahead`] finds them.  Each sound is judged by its own start,
/// so that sounds that start together are never split, and those that start
/// at the instant of GO are always among them.
pub(super) fn upcoming(
    workspace: &Workspace,
    next: &[(&Cue, f64)],
    ahead: f64,
    devices: impl Fn(&Cue) -> Vec<Key>,
) -> Vec<Ask> {
    let fired = workspace.active().iter().filter_map(|active| {
        let clip = active.pending().filter(|_| active.starts_in() <= ahead)?;
        let cue = workspace.cue(active.id)?;
        Some(asks(
            cue,
            devices(cue),
            Wanted::new(workspace.path(cue)?, clip),
            active.level,
        ))
    });
    let next = next.iter().filter_map(|&(cue, delay)| {
        let starts = delay + widen(cue.pre_wait.value());
        let clip = cue.clip().filter(|_| cue.sounds() && starts <= ahead)?;
        Some(asks(
            cue,
            devices(cue),
            Wanted::new(workspace.path(cue)?, clip),
            cue.level,
        ))
    });
    fired
        .chain(next)
        .flatten()
        .unique_by(|ask| (ask.cue, ask.device.clone()))
        .collect()
}

/// Returns the asks for the sound of `cue` on each of `devices`
fn asks(cue: &Cue, devices: Vec<Key>, wanted: Wanted, level: f32) -> Vec<Ask> {
    devices
        .into_iter()
        .map(|device| Ask {
            cue: cue.id,
            device,
            wanted: wanted.clone(),
            level,
        })
        .collect()
}
