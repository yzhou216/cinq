// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ways for tests to set the patience of an opener and to count its threads

use std::time::Duration;

use super::Opener;

impl Opener {
    /// Returns the opener that tells after `patience` that an open does not
    /// answer
    pub(in crate::back::audio) fn patient(self, patience: Duration) -> Self {
        Self { patience, ..self }
    }

    /// Returns how many threads of devices are running
    pub(in crate::back::audio) fn lanes(&self) -> usize {
        self.lanes.len()
    }
}
