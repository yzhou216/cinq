// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sounds of the mix, the commands that add and change them, and what goes
//! back to the main thread

use kira::backend::Renderer;

use crate::back::audio::patch::Gains;

/// Sound that the stream mixes, by the identity that the main thread gave
/// it
pub(in crate::back::audio::sound::mixer) struct Slot {
    pub(super) id: u64,
    pub(super) renderer: Renderer,
    /// Gains as they stand, which ramp toward `target`
    pub(super) gains: Gains,
    pub(super) target: Gains,
    /// Frames left of the ramp
    pub(super) ramp: usize,
    /// Whether the sound fades out and goes once its ramp ends
    pub(super) leaving: bool,
}

pub(in crate::back::audio::sound::mixer) enum Command {
    Add(Box<Slot>),
    Route(u64, Gains),
    Remove(u64),
}

impl Command {
    pub(in crate::back::audio::sound::mixer) fn add(
        id: u64,
        renderer: Renderer,
        gains: Gains,
    ) -> Self {
        Self::Add(Box::new(Slot {
            id,
            renderer,
            gains: gains.clone(),
            target: gains,
            ramp: 0,
            leaving: false,
        }))
    }

    /// Returns the identity of the sound that the command is for
    pub(in crate::back::audio::sound::mixer) fn id(&self) -> u64 {
        match self {
            Self::Add(slot) => slot.id,
            Self::Route(id, _) | Self::Remove(id) => *id,
        }
    }
}

/// What the stream no longer needs, which the main thread frees
pub(in crate::back::audio::sound::mixer) enum Gone {
    Slot(Box<Slot>),
    Gains(Gains),
}

impl Gone {
    /// Frees what the stream handed back, on the thread that calls it
    pub(in crate::back::audio::sound::mixer) fn free(self) {
        match self {
            Self::Slot(slot) => drop(slot),
            Self::Gains(gains) => drop(gains),
        }
    }
}

impl Slot {
    /// Adds the stereo frames of `stereo` into `out`, frames of `channels`
    /// channels, at the gains of the slot
    pub(super) fn mix_into(&mut self, out: &mut [f32], channels: usize, stereo: &[f32]) {
        let left = self.ramp;
        let span = left.min(stereo.len() / 2);
        self.gains
            .iter_mut()
            .zip(self.target.iter())
            .enumerate()
            .filter(|(_, (from, to))| **from != [0.0; 2] || **to != [0.0; 2])
            .for_each(|(channel, (from, to))| {
                let start = *from;
                let step = if left == 0 {
                    [0.0; 2]
                } else {
                    [
                        (to[0] - start[0]) / left as f32,
                        (to[1] - start[1]) / left as f32,
                    ]
                };
                let at = |frame: usize| {
                    if frame < span {
                        let done = (frame + 1) as f32;
                        [start[0] + step[0] * done, start[1] + step[1] * done]
                    } else {
                        *to
                    }
                };
                out.iter_mut()
                    .skip(channel)
                    .step_by(channels)
                    .zip(stereo.as_chunks::<2>().0)
                    .enumerate()
                    .for_each(|(frame, (sample, sound))| {
                        let gain = at(frame);
                        *sample += sound[0] * gain[0] + sound[1] * gain[1];
                    });
                *from = match span {
                    _ if span == left => *to,
                    0 => start,
                    _ => at(span - 1),
                };
            });
        self.ramp -= span;
    }
}
