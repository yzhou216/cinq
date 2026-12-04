// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ways for tests to read and move the waits of the looks at devices

use std::time::{Duration, Instant};

use super::Probes;
use crate::back::audio::patch::Key;

impl Probes {
    /// Returns how long to wait after the latest look at the device of `key`
    pub(super) fn wait(&self, key: &Key) -> Option<Duration> {
        self.0.get(key).map(|probe| probe.wait)
    }

    /// Makes the latest look at the device of `key` `age` ago, counted from
    /// now, so that the time that a test took since an earlier look does not
    /// add to its age, however busy the machine is
    pub(in crate::back::audio) fn aged(&mut self, key: &Key, age: Duration) {
        if let Some(probe) = self.0.get_mut(key) {
            probe.at = Instant::now()
                .checked_sub(age)
                .expect("the clock is past it");
        }
    }
}
