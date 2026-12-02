// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening of the device of a mixer, and the stream that plays it

use std::collections::VecDeque;

use kira::backend::cpal::cpal::{
    self, Device, I24, SampleFormat, Stream,
    traits::{HostTrait, StreamTrait},
};
use rtrb::RingBuffer;

use super::{COMMANDS, Mix, Mixer, SOUNDS, Tells, config, stream};
use crate::back::audio::{Fault, devices::device, sound::opener::Hold};

/// Returns the device whose ID is `device`, or the only one named `name` on
/// a machine that gives it another ID, or the default device without an ID
fn chosen_device(device: Option<&str>, name: Option<&str>) -> Result<Device, String> {
    match device {
        Some(id) => device::find(id, name),
        None => cpal::default_host()
            .default_output_device()
            .ok_or_else(|| "there is no default audio device".to_owned()),
    }
}

impl Mixer {
    /// Opens the device whose ID is `device`, or the only one named `name`
    /// on a machine that gives it another ID, or the default device without
    /// an ID, with `channels` channels or more
    pub(in crate::back::audio::sound) fn open(
        device: Option<&str>,
        name: Option<&str>,
        channels: u16,
    ) -> Result<(Self, Stream), Fault> {
        Self::start(
            &chosen_device(device, name).map_err(Fault::Missing)?,
            channels,
        )
    }

    /// Returns how many channels the device whose ID is `device`, or the
    /// default device without one, would open with for `channels`, without
    /// opening it, or none where it is not there or cannot play
    pub(in crate::back::audio::sound) fn offers(
        device: Option<&str>,
        name: Option<&str>,
        channels: u16,
    ) -> Option<u16> {
        let (config, _) = config(&chosen_device(device, name).ok()?, channels).ok()?;
        Some(config.channels)
    }

    fn start(found: &Device, channels: u16) -> Result<(Self, Stream), Fault> {
        let (config, format) = config(found, channels)?;
        let (commands, taken) = RingBuffer::new(COMMANDS);
        let (handed, gone) = RingBuffer::new(COMMANDS);
        let mix = Mix::new(
            usize::from(config.channels),
            config.sample_rate,
            SOUNDS,
            taken,
            handed,
        );
        let tells = Tells::new();
        let stream = match format {
            SampleFormat::I32 => stream::<i32>(found, config, mix, tells.clone()),
            SampleFormat::I24 => stream::<I24>(found, config, mix, tells.clone()),
            SampleFormat::I16 => stream::<i16>(found, config, mix, tells.clone()),
            _ => stream::<f32>(found, config, mix, tells.clone()),
        }
        .map_err(Fault::Refused)?;
        stream
            .play()
            .map_err(|error| Fault::Refused(error.to_string()))?;
        let mixer = Self {
            _hold: None,
            commands,
            gone,
            sample_rate: config.sample_rate,
            channels: config.channels,
            asked: channels,
            tells,
            next: 0,
            waiting: VecDeque::new(),
        };
        Ok((mixer, stream))
    }

    /// Returns the mixer with `hold` on the stream that plays it, which
    /// closes the stream once the mixer goes
    pub(in crate::back::audio::sound) fn held(self, hold: Hold) -> Self {
        Self {
            _hold: Some(hold),
            ..self
        }
    }
}
