// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Mixer without a device, for tests that play through a mix that they
//! render

use std::{collections::VecDeque, sync::atomic::Ordering};

use rtrb::RingBuffer;

use super::{COMMANDS, Mix, Mixer, Tells};

impl Mixer {
    /// Returns a mixer without a device, whose ring of commands holds
    /// `capacity`, and the mix that the stream of a device would run
    pub(in crate::back::audio) fn bench(
        channels: u16,
        asked: u16,
        sample_rate: u32,
        capacity: usize,
    ) -> (Self, Mix) {
        let (commands, taken) = RingBuffer::new(capacity);
        let (handed, gone) = RingBuffer::new(COMMANDS);
        let mix = Mix::new(usize::from(channels), sample_rate, 8, taken, handed);
        let mixer = Self {
            _hold: None,
            commands,
            gone,
            sample_rate,
            channels,
            asked,
            tells: Tells::new(),
            next: 0,
            waiting: VecDeque::new(),
        };
        (mixer, mix)
    }
}

impl Mixer {
    /// Makes the stream of the mixer tell that it was lost for `reason`, as
    /// a device that goes away while it plays does
    pub(in crate::back::audio) fn lose(&self, reason: &str) {
        *self
            .tells
            .error
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(reason.to_owned());
        self.tells.lost.store(true, Ordering::Relaxed);
    }
}
