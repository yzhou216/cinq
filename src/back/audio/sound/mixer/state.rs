// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a mixer tells about its device and its stream

use std::{sync::atomic::Ordering, time::Duration};

use super::{Mixer, stalled};

impl Mixer {
    pub(in crate::back::audio::sound) fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub(in crate::back::audio) fn channels(&self) -> u16 {
        self.channels
    }

    pub(in crate::back::audio) fn asked(&self) -> u16 {
        self.asked
    }

    /// Returns why the stream stopped, which is the latest error that it
    /// told, if any.  The stream has stopped if it told an error after which
    /// it must be built anew, or if it has asked for no sound for
    /// [`stall::STALL`].  Errors of the first kind tell at once, since an
    /// ASIO driver that asks to be reset may play on, and a device that goes
    /// or takes another sample rate need not hold the cues.  Other errors
    /// alone do not tell, since ALSA plays on after an underrun or a failed
    /// look at its buffer, where WASAPI ends the stream after any failed
    /// call.
    pub(in crate::back::audio) fn failure(&self) -> Option<String> {
        // Stream that has called has done so after its start, so zero
        // nanoseconds mean that it has not
        let tells = &self.tells;
        let nanos = tells.called.load(Ordering::Relaxed);
        let called = (nanos > 0).then(|| Duration::from_nanos(nanos));
        let stalled = stalled(tells.started.elapsed(), called);
        (tells.lost.load(Ordering::Relaxed) || stalled).then(|| {
            tells
                .error
                .lock()
                .ok()
                .and_then(|error| error.clone())
                .unwrap_or_else(|| "the device stopped asking for sound".to_owned())
        })
    }
}
