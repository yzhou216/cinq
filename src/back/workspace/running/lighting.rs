// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rules of lights: the light patch, and the levels of its instruments,
//! which light cues fade and which stay once their cue has ended
//!
//! As in QLab, a light cue sets only the instruments that it names, so that
//! the others keep the levels that earlier cues gave them, and it takes
//! each instrument it names over from an older light cue that is still
//! fading it.  A fade follows the progress of its cue, so that it pauses
//! with the cue, and stopping the cue, as a panic does, leaves its
//! instruments where the fade has brought them.

use std::collections::BTreeMap;

use crate::back::{
    Active, Change, CueId, Instrument, InstrumentId, PatchEdit, Workspace,
    patch::{DARK, SLOTS, next_identity},
};

/// DMX channels of a universe
pub type Universe = [u8; SLOTS];

/// Level of an instrument in percent, with the fade that moves it
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::back::workspace) struct Dimmer {
    level: f32,
    fade: Option<Glide>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Glide {
    run: u32,
    from: f32,
    to: f32,
}

impl Dimmer {
    /// Follows the progress of the fade's run, and stays where it is once
    /// the run has ended
    fn followed(self, active: &[Active]) -> Self {
        let Some(glide) = self.fade else {
            return self;
        };
        let progress = active
            .iter()
            .find(|active| active.run == glide.run)
            .map(Active::progress);
        match progress {
            Some(progress) if progress < 1.0 => Self {
                level: glide.from + (glide.to - glide.from) * progress,
                ..self
            },
            Some(_) => Self {
                level: glide.to,
                fade: None,
            },
            None => Self { fade: None, ..self },
        }
    }
}

impl Workspace {
    pub fn patch(&self) -> &[Instrument] {
        &self.patch
    }

    /// Returns the level in percent, which is 0 until a light cue sets it
    pub fn light_level(&self, id: InstrumentId) -> f32 {
        self.dimmers.get(&id).map_or(0.0, |dimmer| dimmer.level)
    }

    /// Returns the DMX channels of each universe that the patch uses, where
    /// instruments that share an address set it to the highest of their
    /// levels
    pub fn universes(&self) -> BTreeMap<u16, Universe> {
        self.patch
            .iter()
            .fold(BTreeMap::new(), |mut universes, instrument| {
                let channels = universes.entry(instrument.universe).or_insert(DARK);
                let channel = &mut channels[usize::from(instrument.address) - 1];
                *channel = (*channel).max(dmx(self.light_level(instrument.id)));
                universes
            })
    }

    /// An instrument added takes no identity that a light cue names or that
    /// holds a level, so that the levels of a removed instrument, which undo
    /// brings back, never pass to another.
    pub(in crate::back::workspace) fn patched(self, edit: PatchEdit) -> Self {
        let before = self.patch.clone();
        let after = edit
            .clone()
            .applied(before.clone(), self.taken_instruments());
        if after == before {
            return self;
        }
        self.with_patch(after.clone()).recorded(Change::Patched {
            edit,
            before,
            after,
        })
    }

    /// Returns the identities that an instrument added cannot take
    fn taken_instruments(&self) -> impl Iterator<Item = InstrumentId> + '_ {
        let named = self.cues().flat_map(|cue| cue.lights.keys().copied());
        self.patch
            .iter()
            .map(|instrument| instrument.id)
            .chain(named)
            .chain(self.dimmers.keys().copied())
    }

    /// Returns whether an identity is left for another instrument, which
    /// tells an instrument refused for want of one from one refused for want
    /// of an address
    pub fn has_identity_left(&self) -> bool {
        next_identity(self.taken_instruments()).is_some()
    }

    pub(in crate::back::workspace) fn with_patch(self, patch: Vec<Instrument>) -> Self {
        Self { patch, ..self }
    }

    /// Starts the fades of light cue `id` from the levels that its
    /// instruments have now
    pub(super) fn lit(self, id: CueId, run: u32) -> Self {
        let Some(cue) = self.cue(id) else {
            return self;
        };
        let fades: Vec<(InstrumentId, Dimmer)> = cue
            .lights
            .iter()
            .map(|(&instrument, &to)| {
                let from = self.light_level(instrument);
                let fade = Some(Glide { run, from, to });
                (instrument, Dimmer { level: from, fade })
            })
            .collect();
        let dimmers = self.dimmers.into_iter().chain(fades).collect();
        Self { dimmers, ..self }
    }

    /// Moves each fade on to the progress that its run has made
    pub(super) fn dimmed(self) -> Self {
        let dimmers = self
            .dimmers
            .iter()
            .map(|(&id, dimmer)| (id, dimmer.followed(&self.active)))
            .collect();
        Self { dimmers, ..self }
    }
}

/// Returns the value that DMX carries for `level`, in percent
pub fn dmx(level: f32) -> u8 {
    (level.clamp(0.0, 100.0) * 2.55).round() as u8
}
