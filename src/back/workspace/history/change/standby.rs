// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where standby was and where a move of it left it

use crate::back::CueId;

#[derive(Debug, Clone, Copy)]
pub struct Standby {
    pub list: usize,
    pub before: Option<CueId>,
    pub after: Option<CueId>,
}

impl Standby {
    pub(in crate::back::workspace::history) fn reversed(self) -> Self {
        Self {
            before: self.after,
            after: self.before,
            ..self
        }
    }

    /// Returns the move that leaves standby where it was
    pub(super) fn unmoved(self) -> Self {
        Self {
            after: self.before,
            ..self
        }
    }
}
