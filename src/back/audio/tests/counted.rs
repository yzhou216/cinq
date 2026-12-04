// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoders of the WAV files of the tests that count what they decode.  Kira
//! decodes on a thread of its own that fills a buffer of frames ahead of the
//! sound, so a test that plays a sound must let that thread catch up, or the
//! sound starves, or reads a command late, as the machine happens to schedule
//! the thread.  A test waits on the count instead of on the clock.

mod files;

use std::{
    fs, io,
    path::Path,
    sync::{Arc, Mutex},
};

use kira::{
    Frame,
    sound::{
        FromFileError,
        streaming::{Decoder, StreamingSoundData},
    },
};

use crate::{
    back::audio::{
        reason,
        sound::preload::{Opened, Wanted},
    },
    lock::lock,
    waiting,
};

pub(super) use files::Files;

/// Frames that kira's buffer between the decoder and the sound holds, the
/// first of which is the one that the sound has played last
const BUFFER: usize = 16_384;

/// What the thread of a decoder has done
#[derive(Default)]
pub(super) struct Record {
    /// Whether kira has begun to decode, which it does as it plays the sound
    sought: bool,
    /// Frames that it has decoded, which is one a call
    decoded: usize,
    /// Calls that failed for want of a frame in the file
    failed: usize,
    /// Whether the thread has ended and let the decoder go
    ended: bool,
}

impl Record {
    /// Returns whether the thread has read ahead as far as it will of a
    /// sound that has taken `popped` frames from the buffer: the buffer is
    /// full, or the file is read to its end, or fails.  A second failure
    /// comes after kira has noted the first, which stops the sound when it
    /// next plays.
    pub(super) fn filled(&self, popped: usize) -> bool {
        self.ended || self.failed >= 2 || self.decoded + 1 >= popped + BUFFER
    }
}

/// Decoder of a WAV file of 16 bits that hands kira one frame a call, so that
/// each frame it buffers is a call to count.  A file that holds fewer frames
/// than its header promises, as one cut short does, fails where it ends.
pub(super) struct Counted {
    rate: u32,
    channels: usize,
    /// Frames that the header promises
    promised: usize,
    /// Samples that the file holds
    samples: Vec<f32>,
    /// Frame that the next call hands over
    next: usize,
    record: Arc<Mutex<Record>>,
}

impl Counted {
    /// Returns the decoder of the WAV file `wav`, with what it records
    pub(super) fn of(wav: &[u8]) -> (Self, Arc<Mutex<Record>>) {
        let record = Arc::new(Mutex::new(Record::default()));
        let channels = usize::from(u16::from_le_bytes([wav[22], wav[23]]));
        let data = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        let decoder = Self {
            rate: u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
            channels,
            promised: usize::try_from(data)
                .expect("the file of a test is far shorter than usize holds")
                / (2 * channels),
            samples: wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|sample| f32::from(i16::from_le_bytes(*sample)) / 32768.0)
                .collect(),
            next: 0,
            record: Arc::clone(&record),
        };
        (decoder, record)
    }

    fn frame(&self, index: usize) -> Option<Frame> {
        let at = index * self.channels;
        match self.samples.get(at..at + self.channels)? {
            [mono] => Some(Frame::from_mono(*mono)),
            [left, right] => Some(Frame::new(*left, *right)),
            _ => None,
        }
    }
}

impl Decoder for Counted {
    type Error = FromFileError;

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn num_frames(&self) -> usize {
        self.promised
    }

    fn decode(&mut self) -> Result<Vec<Frame>, FromFileError> {
        let mut record = lock(&self.record);
        let frame = self.frame(self.next).ok_or_else(|| {
            record.failed += 1;
            FromFileError::IoError(io::ErrorKind::UnexpectedEof.into())
        })?;
        self.next += 1;
        record.decoded += 1;
        Ok(vec![frame])
    }

    fn seek(&mut self, index: usize) -> Result<usize, FromFileError> {
        self.next = index;
        lock(&self.record).sought = true;
        Ok(index)
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        lock(&self.record).ended = true;
    }
}

/// Records of the decoders that a test has opened, which it waits on
#[derive(Clone, Default)]
pub(super) struct Decoders(Arc<Mutex<Vec<Arc<Mutex<Record>>>>>);

impl Decoders {
    /// Opens the WAV file at `path` as a sound that the decoders count
    pub(super) fn open(&self, path: &Path) -> Result<Opened, String> {
        let wav = fs::read(path).map_err(|error| reason(FromFileError::IoError(error)))?;
        let (decoder, record) = Counted::of(&wav);
        lock(&self.0).push(record);
        Ok(StreamingSoundData::from_decoder(decoder))
    }

    /// Returns what opens the file of each sound that a preloader makes, in
    /// place of its decoder of files
    pub(super) fn opener(
        &self,
    ) -> impl Fn(&Wanted) -> Result<Opened, String> + Send + Sync + 'static {
        let decoders = self.clone();
        move |wanted| decoders.open(&wanted.path)
    }

    /// Waits until every sound that plays has its buffer full, or its file
    /// read to the end, so that a test which plays less than a buffer never
    /// waits on a thread that the machine has not scheduled
    pub(super) fn filled(&self) {
        let records = lock(&self.0).clone();
        waiting::until("the decoders filling their buffers", || {
            records
                .iter()
                .all(|record| {
                    let record = lock(record);
                    !record.sought || record.filled(0)
                })
                .then_some(())
        });
    }
}
