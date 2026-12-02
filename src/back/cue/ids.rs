// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Map keyed by the identity of a cue
//!
//! The identities are small numbers that the program hands out itself, so
//! the keyed hash of the standard library, which guards against keys that an
//! attacker picks, only slows each lookup.  A list of thousands of cues is
//! looked up row by row in every frame of the window.

use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

use super::CueId;

/// Odd multiplier of the golden ratio, which spreads consecutive numbers over
/// the high bits that the table takes its control bytes from, while the low
/// bits that pick the slot stay distinct for distinct numbers
const SPREAD: u64 = 0x9E37_79B9_7F4A_7C15;

/// Hasher that multiplies the identity by [`SPREAD`]
#[derive(Default)]
pub struct IdHasher(u64);

impl Hasher for IdHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 = bytes.iter().fold(self.0, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(SPREAD)
        });
    }

    fn write_u32(&mut self, id: u32) {
        self.0 = u64::from(id).wrapping_mul(SPREAD);
    }
}

pub type IdMap<V> = HashMap<CueId, V, BuildHasherDefault<IdHasher>>;
