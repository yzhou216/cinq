// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the tests read of the measures kept, which the interface never needs

use super::Measures;

impl Measures {
    /// Returns the number of the latest measure that was asked for, which a
    /// test answers as the widgets would
    pub(in crate::front::update) fn serial(&self) -> u64 {
        self.serial
    }
}
