// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Asking the thread for the sounds that runs may start next

use std::mem;

use super::{Ask, Preloaded, Preloader, Spot, Wanted};
#[cfg(test)]
use crate::back::{CueId, audio::patch::Key};

impl Preloader {
    /// Takes in the sounds that the thread has made since the last call,
    /// apart from those that are no longer wanted, and lets go of those that
    /// have failed to decode meanwhile, whose decoding would otherwise try
    /// again without pause until a run takes them
    pub(in crate::back::audio) fn collect(&mut self) {
        self.hurry.collect();
        self.made.try_iter().for_each(|(spot, wanted, sound)| {
            if self.asked.get(&spot) == Some(&wanted) {
                self.asked.remove(&spot);
                self.ready.insert(spot, (wanted, sound));
            }
        });
        self.ready = mem::take(&mut self.ready)
            .into_iter()
            .map(|(spot, (wanted, sound))| (spot, (wanted, sound.and_then(Preloaded::unfailed))))
            .collect();
    }

    /// Returns whether every sound asked for `cue` is made, and some is, so
    /// that a run starts it on all its devices without waiting
    #[cfg(test)]
    pub(in crate::back::audio) fn ready(&self, cue: CueId) -> bool {
        self.ready.keys().any(|(ready, _)| *ready == cue)
            && !self.asked.keys().any(|(asked, _)| *asked == cue)
    }

    /// Returns whether a sound is made ready for `cue` on `device`
    #[cfg(test)]
    pub(in crate::back::audio) fn ready_on(&self, cue: CueId, device: &Key) -> bool {
        self.ready.contains_key(&(cue, device.clone()))
    }

    /// Returns whether what was made ready for `cue` is a failure
    #[cfg(test)]
    pub(in crate::back::audio) fn failed(&self, cue: CueId) -> bool {
        self.ready
            .iter()
            .any(|((ready, _), (_, sound))| *ready == cue && sound.is_err())
    }

    /// Makes ready the sounds of `upcoming`, apart from those that are ready
    /// or asked for already, and lets go of any other
    pub(in crate::back::audio) fn want(&mut self, upcoming: Vec<Ask>) {
        let wants = |(cue, device): &Spot, sound: &Wanted| {
            upcoming
                .iter()
                .any(|ask| ask.cue == *cue && ask.device == *device && ask.wanted == *sound)
        };
        self.ready.retain(|spot, (made, _)| wants(spot, made));
        self.asked.retain(|spot, asked| wants(spot, asked));
        let missing: Vec<Ask> = upcoming
            .into_iter()
            .filter(|ask| {
                let spot = (ask.cue, ask.device.clone());
                !self.ready.contains_key(&spot) && !self.asked.contains_key(&spot)
            })
            .collect();
        missing.into_iter().for_each(|ask| {
            self.asked
                .insert((ask.cue, ask.device.clone()), ask.wanted.clone());
            // Fails only once the thread has panicked outside the making of
            // a sound, after which GO opens every file itself
            let _ = self.asks.send(ask);
        });
    }
}
