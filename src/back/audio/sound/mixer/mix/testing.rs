// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ways for tests to look inside a mix

use super::Mix;

impl Mix {
    /// Returns how many sounds the mix holds, those that fade out included
    pub(in crate::back::audio) fn sounds(&self) -> usize {
        self.slots.len()
    }
}
