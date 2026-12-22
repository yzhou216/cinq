// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which side of the selection the rows that an add or a paste makes go on

use crate::back::{CueId, Place};

/// Side of the selected row that added or pasted rows go on
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Above,
    Below,
}

impl Side {
    /// Returns the place on this side of the `selected` cue, or the end of
    /// the list without one
    pub fn place(self, selected: Option<CueId>) -> Place {
        selected.map_or(Place::End, |id| match self {
            Self::Above => Place::Before(id),
            Self::Below => Place::After(id),
        })
    }
}
