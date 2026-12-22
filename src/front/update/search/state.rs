// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! State of a search, the line while it is open and the search accepted last

use super::{line::Recall, matching::Folded};
use crate::{
    back::{CueId, Revision},
    front::{
        Direction, Spot,
        update::{Rows, ShowId},
    },
};

pub(in crate::front) struct Search {
    pub text: String,
    /// Way through the list, which is up it for Vim's `?`
    pub direction: Direction,
    /// Selection as it was when the line opened, where cancelling the search
    /// puts it back and where the search looks first
    pub(super) began: Spot,
    pub(super) missed: bool,
    /// Whether the line tells so, which it does for a while
    pub warned: bool,
    /// Searches that the keys of recall went through, while the text is one of
    /// them
    pub(super) recall: Option<Recall>,
    /// Collapsed groups that the preview expanded to show the match, which
    /// close again once the match moves elsewhere or the search is cancelled
    pub(super) opened: Vec<CueId>,
    /// Texts of the rows, which the line keeps while it is open
    pub(super) taken: Taken,
}

/// Texts of the rows that a search line looks through, [`Folded`], with the
/// rows and the show that they were taken from, so that a key typed into the
/// line takes them anew only once either has changed
pub(super) struct Taken {
    pub(super) from: Source,
    pub(super) rows: Folded,
}

/// Rows that the texts of a search line were taken from, and the show as it
/// stood then
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Source {
    pub(super) rows: Rows,
    /// Opening that brought the show, since two shows can share a revision
    pub(super) show: ShowId,
    /// Revision of the show [without folds](Revision::without_folds)
    pub(super) revision: Revision,
    /// Count of the reads of the files of cues, which change the lengths
    /// that the Action column tells and leave the revision as it is
    pub(super) reads: u64,
}

/// Search accepted last, which the keys of the next and previous match
/// repeat
#[derive(Default, Clone)]
pub(in crate::front) struct Searched {
    pub text: String,
    pub direction: Direction,
    /// Searches accepted before, oldest first, which the keys of recall go
    /// through.  Nothing clears them.
    pub history: Vec<String>,
}

impl Search {
    pub(super) fn opened_at(began: Spot, direction: Direction, taken: Taken) -> Self {
        Self {
            text: String::new(),
            direction,
            began,
            missed: false,
            warned: false,
            recall: None,
            opened: Vec::new(),
            taken,
        }
    }
}
