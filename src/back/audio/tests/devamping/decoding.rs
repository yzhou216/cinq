// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A decoder that a test can wait on.  Kira decodes on a thread of its own
//! that fills a buffer of frames ahead of the sound, so a test that moves the
//! sound on in steps of fake time must let that thread catch up after each
//! step, or its sound starves, or reads a command late, as the machine
//! happens to schedule the thread.

use std::sync::{Arc, Mutex};

use kira::{
    Frame,
    sound::{FromFileError, streaming::Decoder},
};

use super::{FRAMES, RATE};
use crate::{lock::lock, waiting};

/// Frames that kira's buffer between the decoder and the sound holds, the
/// first of which is the one that the sound has played last
const BUFFER: usize = 16_384;

/// What the thread of the decoder has done
#[derive(Default)]
struct Record {
    /// Frames that it has decoded, which is one a call
    decoded: usize,
    /// Whether the thread has ended and let the decoder go
    ended: bool,
}

/// Silence of `frames` frames that kira decodes one frame at a time, so that
/// each frame it buffers is a call to count
pub(super) struct Silence {
    rate: u32,
    frames: usize,
    record: Arc<Mutex<Record>>,
}

impl Decoder for Silence {
    type Error = FromFileError;

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn num_frames(&self) -> usize {
        self.frames
    }

    fn decode(&mut self) -> Result<Vec<Frame>, FromFileError> {
        lock(&self.record).decoded += 1;
        Ok(vec![Frame::ZERO])
    }

    fn seek(&mut self, index: usize) -> Result<usize, FromFileError> {
        Ok(index)
    }
}

impl Drop for Silence {
    fn drop(&mut self) {
        lock(&self.record).ended = true;
    }
}

/// What a test knows of the buffer of a decoder, which tells how many frames
/// the decoder owes it
pub(super) struct Decoding {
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
    pub(super) fn of(wav: &[u8]) -> (Silence, Self) {
        let record = Arc::new(Mutex::new(Record::default()));
        let rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
        let decoder = Silence {
            rate,
            frames: wav.len().saturating_sub(44) / 2,
            record: Arc::clone(&record),
        };
        let decoding = Self {
            record,
            rate,
            fraction: 0.0,
            popped: 0,
        };
        (decoder, decoding)
    }

    /// Returns what a test knows once the sound has played one step of the
    /// backend, which takes frames from the buffer unless the sound is paused,
    /// counted as kira does, so that it never differs by a frame
    pub(super) fn played(self, paused: bool) -> Self {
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
    pub(super) fn filled(self) -> Self {
        waiting::until("the decoder filling its buffer", || {
            let record = lock(&self.record);
            (record.ended || record.decoded + 1 >= self.popped + BUFFER).then_some(())
        });
        self
    }
}
