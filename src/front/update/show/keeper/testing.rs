// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the tests ask of the keeper, which closing the window never does

use super::{
    Keeper, locked,
    settling::{after, settling},
};

impl Keeper {
    /// Has the thread run `then` once it has made every change sent before
    pub(in crate::front::update::show) fn after(&self, then: impl FnOnce() + Send + 'static) {
        after(&self.jobs, then);
    }

    /// Waits for the thread to make every change sent to it so far, without
    /// the limit that closing the window keeps
    pub(in crate::front::update::show) fn settled(&self) {
        let _ = settling(&self.jobs).recv();
    }

    /// Returns how many drafts wait for the thread
    pub(in crate::front::update::show) fn drafts_waiting(&self) -> usize {
        locked(&self.waiting).len()
    }
}
