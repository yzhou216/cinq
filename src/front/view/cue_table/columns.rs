// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Columns of the cue list, with the text of each

pub(super) mod states;

use itertools::Itertools;
use strum::{IntoStaticStr, VariantArray};
use unicode_width::UnicodeWidthStr;

use super::{RADIO, STATE_ROOM, TARGET_MOST, layout::Known};
use crate::{
    back::{Cue, Groups, Workspace, one_line},
    front::view::{char_width, format, widest},
};
pub(super) use states::{Line, Look, counted, shown_lines};

#[derive(Clone, Copy, PartialEq, Eq, VariantArray, IntoStaticStr)]
pub(super) enum Column {
    #[strum(serialize = "#")]
    Number,
    Type,
    Name,
    Target,
    Pre,
    Action,
    Post,
    Then,
    State,
}

impl Column {
    /// Columns that give way in turn, the first to go first, when the list
    /// is too narrow to leave a name room to be read.  The Action column goes
    /// last, so that the State column can keep a word of its states and the
    /// name its least beside the number.
    pub(super) const YIELDING: [Column; 6] = [
        Column::Post,
        Column::Pre,
        Column::Then,
        Column::Type,
        Column::Target,
        Column::Action,
    ];

    pub(super) fn title(self) -> &'static str {
        self.into()
    }

    /// Returns the text of `cue` in the column, where `known` holds what the
    /// State column looks up for every row: the instruments of the patch that
    /// it checks light cues against, and the runs of the cues.
    pub(super) fn text(
        self,
        workspace: &Workspace,
        groups: &Groups,
        known: &Known,
        cue: &Cue,
    ) -> String {
        match self {
            Column::Number => cue.number.clone(),
            Column::Type => cue.kind.to_string(),
            Column::Name => one_line(&cue.name),
            Column::Target => format::target(workspace, groups, cue),
            Column::Pre => format::wait(cue.pre_wait.value().into()),
            Column::Action => format::action(workspace, groups, cue),
            // Cue in a group goes on to no cue and ignores its post-wait
            Column::Post | Column::Then if groups.group_of(cue.id).is_some() => String::new(),
            Column::Post => format::post_wait(cue),
            Column::Then => format::advance(cue.advance).to_owned(),
            Column::State => {
                // Column has a fixed width, so that no output failing changes it
                let look = Look::default()
                    .with_next(groups.list().standby == Some(cue.id))
                    .with_patched(&known.patched)
                    .with_running(&known.running);
                shown_lines(workspace, groups, cue, look)
                    .into_iter()
                    .map(|(line, _)| line)
                    .join("\n")
            }
        }
    }

    /// Returns the text of every cue of the list in the column, in the order
    /// of the list, which `known` keeps once it has worked them out, as the
    /// width, the columns that show, and the heights of the rows each ask for
    /// them all
    pub(super) fn texts<'k>(
        self,
        workspace: &Workspace,
        groups: &Groups,
        known: &'k Known,
    ) -> &'k [String] {
        known.texts[self as usize].get_or_init(|| {
            groups
                .list()
                .cues
                .iter()
                .map(|cue| self.text(workspace, groups, known, cue))
                .collect()
        })
    }

    /// Returns whether the list shows the column at all, which a yielding
    /// column that holds no text in any row does not, as it tells nothing.
    /// A list with no cue keeps them all, so that its header names them.
    pub(super) fn shown(self, workspace: &Workspace, groups: &Groups, known: &Known) -> bool {
        let cues = &groups.list().cues;
        !Self::YIELDING.contains(&self)
            || cues.is_empty()
            || self
                .texts(workspace, groups, known)
                .iter()
                .any(|text| !text.is_empty())
    }

    /// Returns the columns of the font that the longest text of the column
    /// takes, its title included
    pub(super) fn widest(self, workspace: &Workspace, groups: &Groups, known: &Known) -> usize {
        self.texts(workspace, groups, known)
            .iter()
            .map(|text| widest(text.lines()))
            .fold(self.title().width(), usize::max)
    }

    /// Returns none for the name, which takes the room left
    pub(super) fn width(
        self,
        workspace: &Workspace,
        groups: &Groups,
        known: &Known,
    ) -> Option<f32> {
        let widest = || self.widest(workspace, groups, known);
        let width = |columns: usize| columns as f32 * char_width();
        match self {
            Column::Name => None,
            Column::Number => Some(width(widest()) + RADIO),
            Column::Target => Some(width(widest().min(TARGET_MOST))),
            Column::State => Some(width(widest().max(STATE_ROOM))),
            _ => Some(width(widest())),
        }
    }
}
