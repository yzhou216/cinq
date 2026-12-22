// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a test knows of the buffer of a decoder that it counts, which tells
//! how many frames the decoder owes the sound after each step of fake time

use std::sync::{Arc, Mutex};

use super::{FRAMES, RATE};
use crate::{
    back::audio::tests::counted::{Counted, Record},
    lock::lock,
    waiting,
};

/// The buffer of one decoder, as far as the steps of a test have taken from
/// it
pub(in crate::back::audio::tests) struct Decoding {
    record: Arc<Mutex<Record>>,
    /// Frames a second of the sound
    rate: u32,
    /// Share of a frame that the sound has played beyond the whole ones
    fraction: f64,
    /// Frames that the sound has taken from the buffer
    popped: usize,
}

impl Decoding {
    /// Returns the decoder for the WAV file `wav` of silence in one channel
    /// that the tests write, and what a test knows of its buffer
    pub(in crate::back::audio::tests) fn of(wav: &[u8]) -> (Counted, Self) {
        let (decoder, record) = Counted::of(wav);
        let decoding = Self {
            record,
            rate: u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
            fraction: 0.0,
            popped: 0,
        };
        (decoder, decoding)
    }

    /// Returns what a test knows once the sound has played one step of the
    /// backend, which takes frames from the buffer unless the sound is paused,
    /// counted as kira does, so that it never differs by a frame
    pub(in crate::back::audio::tests) fn played(self, paused: bool) -> Self {
        let step = f64::from(self.rate) * (1.0 / f64::from(RATE));
        let (fraction, popped) = (0..if paused { 0 } else { FRAMES }).fold(
            (self.fraction, self.popped),
            |(fraction, popped), _| {
                let next = fraction + step;
                (next - next.floor(), popped + next.floor() as usize)
            },
        );
        Self {
            fraction,
            popped,
            ..self
        }
    }

    /// Waits until the decoder has refilled the buffer, or has ended, and
    /// returns what a test knows
    pub(in crate::back::audio::tests) fn filled(self) -> Self {
        waiting::until("the decoder filling its buffer", || {
            lock(&self.record).filled(self.popped).then_some(())
        });
        self
    }
}
