// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Channels of a device that an output plays on

use std::fmt;

/// Channels of a device that an output plays on, counted from zero
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channels {
    Mono(u16),
    /// Left and right
    Stereo(u16, u16),
}

/// Channels that a device can have, past the 128 of the Dante Virtual
/// Soundcard with a Pro license and of the largest Dante cards, so that a
/// show for them opens while a typo such as 1000 does not
pub const DEVICE_CHANNELS: u16 = 256;

impl Channels {
    /// First two channels, on which Main plays
    pub const MAIN: Self = Self::Stereo(0, 1);

    /// Reads channels as people count them, from one: `3` for a mono
    /// output, and `1-2` or `1,3` for a stereo one
    pub fn parse(text: &str) -> Option<Self> {
        // Digits alone, since a sign parses but writes back without it
        let channel = |text: &str| {
            Some(text.trim())
                .filter(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))
                .and_then(|digits| digits.parse::<u16>().ok())
                .filter(|channel| (1..=DEVICE_CHANNELS).contains(channel))
                .map(|channel| channel - 1)
        };
        match text.split_once(['-', ',']) {
            None => channel(text).map(Self::Mono),
            Some((left, right)) => {
                let (left, right) = (channel(left)?, channel(right)?);
                let pair = text.contains(',') || right == left + 1;
                (pair && left != right).then_some(Self::Stereo(left, right))
            }
        }
    }

    /// Returns the lowest channel, which a device must have for these to
    /// sound at all
    pub fn lowest(self) -> u16 {
        match self {
            Self::Mono(channel) => channel,
            Self::Stereo(left, right) => left.min(right),
        }
    }

    /// Returns how many channels a device needs to hold these
    pub fn needs(self) -> u16 {
        match self {
            Self::Mono(channel) => channel + 1,
            Self::Stereo(left, right) => left.max(right) + 1,
        }
    }
}

impl fmt::Display for Channels {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Mono(channel) => write!(formatter, "{}", channel + 1),
            Self::Stereo(left, right) if right == left + 1 => {
                write!(formatter, "{}-{}", left + 1, right + 1)
            }
            Self::Stereo(left, right) => write!(formatter, "{},{}", left + 1, right + 1),
        }
    }
}
