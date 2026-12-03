// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ways that the tests set up hint mode, which the interface never needs

use super::Hints;

impl Hints {
    /// Returns hint mode with `typed` already typed, over no places
    pub(in crate::front) fn after(typed: &str) -> Self {
        Self {
            typed: typed.to_owned(),
            ..Self::default()
        }
    }
}
