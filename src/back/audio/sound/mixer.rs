// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Mixer of one audio device, which plays the sounds that play on it into
//! the channels of the device that their outputs name
//!
//! The device opens with the fewest channels that it offers at its default
//! sample rate that hold the channels asked for, in the first samples of
//! [`config::FORMATS`] that it takes.  Opening with the most it offers would
//! ask 64 channels of the plug devices of ALSA, which take any number.  A
//! device with fewer channels than asked for opens with all that it has, so
//! that a typo in the channels of one output silences that output alone.
//! The mix itself runs on the thread of the stream, as [`mix`] tells.

#[cfg(test)]
mod bench;
mod commands;
mod config;
mod mix;
mod open;
mod stall;
mod state;
mod stream;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, VecDeque};

use rtrb::{Consumer, Producer};

use crate::back::audio::{Fault, patch::Key, sound::opener::Hold};
use config::config;
pub(in crate::back::audio) use mix::Mix;
use mix::{Command, Gone};
use stall::stalled;
use stream::{Tells, stream};

/// Commands that can wait for the stream at once, far more than one
/// update of the workspace sends
const COMMANDS: usize = 4096;

/// Sounds that one device plays at once before its list of them grows on
/// the thread of the stream
const SOUNDS: usize = 1024;

/// Mixers of the devices, by their keys, or why each could not open
pub(in crate::back::audio) type Mixers = HashMap<Key, Result<Mixer, Fault>>;

/// Returns the channels that the device of `key` opened with, or none where
/// it is not open
pub(in crate::back::audio) fn channels_of(mixers: &Mixers, key: &Key) -> Option<u16> {
    mixers.get(key)?.as_ref().ok().map(Mixer::channels)
}

pub(in crate::back::audio) struct Mixer {
    /// Hold on the stream of the device, which plays as long as the mixer
    /// is kept, and which is absent only in a test that plays through a mix
    /// that it renders
    _hold: Option<Hold>,
    commands: Producer<Command>,
    gone: Consumer<Gone>,
    sample_rate: u32,
    channels: u16,
    /// Channels that the outputs needed as the device opened, which can be
    /// more than it has
    asked: u16,
    tells: Tells,
    /// Identity that the next sound takes
    next: u64,
    /// Changes of gains and removals that the full ring of commands would not
    /// take, which wait for a later sync, oldest first, one at most for each
    /// sound
    waiting: VecDeque<Command>,
}
