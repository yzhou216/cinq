// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the keeper tells of keeping, from how the changes of its thread ended

use super::Keeper;

/// What the keeper tells of keeping the unsaved changes
#[derive(Debug, PartialEq, Eq)]
pub enum Keeping {
    /// Keeping failed, for this reason
    Failed(String),
    /// Keeping works again after a failure
    Mended,
}

impl Keeper {
    /// Returns what the changes that the thread made since the last call
    /// say of keeping, by the newest of them, or none when they say nothing
    /// new: a success tells only after a failure
    pub(super) fn news(&mut self) -> Option<Keeping> {
        let news = self
            .outcomes
            .try_iter()
            .last()
            .map(|outcome| outcome.map_or_else(Keeping::Failed, |()| Keeping::Mended))
            .filter(|news| self.failing || matches!(news, Keeping::Failed(_)));
        self.failing = news
            .as_ref()
            .map_or(self.failing, |news| matches!(news, Keeping::Failed(_)));
        news
    }
}
