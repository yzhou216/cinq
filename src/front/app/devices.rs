// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the interface knows of the audio devices, and when to look for news
//! of them and of the network output

use std::time::Duration;

use crate::back::ListedDevice;

#[derive(Default)]
pub(in crate::front) struct Devices {
    /// Interval at which to look for news of the network output, and of the
    /// audio devices, while either has any
    checks: Option<Duration>,
    /// Audio devices, as they were listed last
    listed: Vec<ListedDevice>,
    /// Number of the latest asking for the audio devices, whose answer alone
    /// applies, since the answers come in any order
    serial: u64,
    /// Number of the latest choice of an audio device, which orders the
    /// writes of the choices to the configuration file
    choices: u64,
}

impl Devices {
    pub(in crate::front) fn checks(&self) -> Option<Duration> {
        self.checks
    }

    pub(in crate::front) fn listed(&self) -> &[ListedDevice] {
        &self.listed
    }

    pub(in crate::front) fn with_checks(self, checks: Option<Duration>) -> Self {
        Self { checks, ..self }
    }

    /// Returns the devices after an asking, with the number of the asking
    pub(in crate::front) fn asked(self) -> (Self, u64) {
        let serial = self.serial + 1;
        (Self { serial, ..self }, serial)
    }

    /// Returns the devices after a choice, with the number of the choice
    pub(in crate::front) fn chose(self) -> (Self, u64) {
        let choices = self.choices + 1;
        (Self { choices, ..self }, choices)
    }

    /// Returns the devices with `listed` as the list, unless the asking that
    /// `serial` numbers has been superseded or the listing failed
    pub(in crate::front) fn with_listing(
        self,
        serial: u64,
        listed: Result<Vec<ListedDevice>, String>,
    ) -> Self {
        if serial != self.serial {
            return self;
        }
        Self {
            listed: listed.unwrap_or(self.listed),
            ..self
        }
    }
}
