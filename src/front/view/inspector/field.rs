// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fields of the inspector, each a labelled input for one setting

mod entry;
mod input;
mod rules;
mod target;
#[cfg(test)]
mod tests;

use strum::IntoStaticStr;

pub(super) use self::rules::unread;
use crate::back::{Cue, Kind};

#[derive(Clone, Copy, PartialEq, IntoStaticStr)]
pub(super) enum Field {
    Number,
    Name,
    Target,
    Notes,
    #[strum(serialize = "Pre-wait")]
    PreWait,
    Duration,
    #[strum(serialize = "Post-wait")]
    PostWait,
    Then,
    Start,
    End,
    #[strum(serialize = "Loop start")]
    LoopStart,
    #[strum(serialize = "Loop end")]
    LoopEnd,
    #[strum(serialize = "Message")]
    Osc,
}

impl Field {
    pub(super) fn label(self, cue: &Cue) -> &'static str {
        match self {
            Field::Target if cue.kind.has_file() => "File",
            Field::Target if cue.kind == Kind::Network => "Destination",
            _ => self.into(),
        }
    }

    /// Returns whether the cue has a row for this field, which a kind with
    /// no file and no target has no use for
    pub(super) fn has_row(self, cue: &Cue) -> bool {
        !matches!(self, Field::Target)
            || !matches!(
                cue.kind,
                Kind::Light | Kind::Group | Kind::Wait | Kind::Memo
            )
    }

    /// Returns the field that takes this one's place in the cue: a network
    /// cue has no duration, so its notes take that row, and its message,
    /// which is as long as a name, takes the row of the notes in the wide
    /// form
    pub(super) fn of(self, cue: &Cue) -> Self {
        match self {
            Field::Notes if cue.kind == Kind::Network => Field::Osc,
            Field::Duration if cue.kind == Kind::Network => Field::Notes,
            _ => self,
        }
    }
}
