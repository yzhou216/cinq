// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How the sounds of a run follow it: its level, its pause state, its
//! loop, and its routing

use std::time::Duration;

use kira::Tween;

use super::{
    Mixers, Voice,
    place::{Place, Play},
};
use crate::back::{
    Active, TICK,
    audio::patch::{Gains, Key},
};

/// Time a sound takes to reach a level the workspace asks for, which
/// outlasts a tick so that fades move smoothly from one tick to the next
const GLIDE: Duration = TICK.saturating_mul(2);

impl Voice {
    /// Sends the sounds any change in the level or pause state of their
    /// run, and takes away their loop once the decoder of their sound,
    /// which a devamp cue has let go on, begins its last pass through the
    /// loop.  Kira decodes a sound about 16384 frames ahead of where it
    /// plays and applies a new loop as it decodes, so the sound leaves the
    /// loop at the end of the pass that the decoder is in.  Before the
    /// decoder reaches the last pass, the sound would leave the loop a pass
    /// too early, and after it has left the pass, too late, which a loop
    /// shorter than the sound decodes ahead would bring about if the loop
    /// went as the clock reaches the last pass.  The clock of the run lies a
    /// buffer of the device ahead of its sound at most, far less than the
    /// sound decodes ahead, so the loop goes as the clock reaches the start
    /// of the last pass less what the sound decodes ahead.
    pub(in crate::back::audio) fn followed(self, active: &Active) -> Self {
        let leaving = self.looped
            && active.sound().is_some_and(|clip| {
                clip.unlooped_from()
                    .is_some_and(|from| active.played() >= from)
            });
        let plays = self
            .plays
            .into_iter()
            .map(|mut play| {
                match (self.paused, active.paused) {
                    (false, true) => play.sound.pause(Tween::default()),
                    (true, false) => play.sound.resume(Tween::default()),
                    _ => {}
                }
                if self.level != active.level {
                    let glide = Tween {
                        duration: GLIDE,
                        ..Tween::default()
                    };
                    play.sound.set_volume(active.level, glide);
                }
                if leaving {
                    play.sound.set_loop_region(None);
                }
                play
            })
            .collect();
        Self {
            plays,
            level: active.level,
            paused: active.paused,
            looped: self.looped && !leaving,
            ..self
        }
    }

    /// Ramps each sound to the gains that `gains` give its device, where
    /// they have changed, as when a send or an output changes while the
    /// run plays
    pub(in crate::back::audio::sound) fn routed(
        self,
        gains: &[(Key, Gains)],
        mixers: &mut Mixers,
    ) -> Self {
        let plays = self
            .plays
            .into_iter()
            .map(|play| play.routed(gains, mixers))
            .collect();
        Self { plays, ..self }
    }
}

impl Play {
    /// Ramps the sound to the gains that `gains` give its device, if they
    /// differ from those it plays at
    fn routed(self, gains: &[(Key, Gains)], mixers: &mut Mixers) -> Self {
        let Some(place) = self.place else {
            return self;
        };
        let wanted = gains.iter().find(|(key, _)| *key == place.key);
        let place = match (wanted, mixers.get_mut(&place.key)) {
            (Some((_, gains)), Some(Ok(mixer))) if *gains != place.gains => {
                mixer.route(place.id, gains.clone());
                Place {
                    gains: gains.clone(),
                    ..place
                }
            }
            _ => place,
        };
        Self {
            place: Some(place),
            ..self
        }
    }
}
