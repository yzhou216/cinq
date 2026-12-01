// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keeping of cue lists, outputs, and patch, which a restore puts in place of
//! those of the show

use super::super::{
    Workspace,
    history::{Change, Kept},
    listed, next_id,
};
use crate::back::CueList;

impl Workspace {
    /// Puts `kept` in place of the lists, outputs, and patch of the show as
    /// one change
    pub(in crate::back::workspace) fn restored(self, kept: Kept) -> Self {
        let before = Kept {
            lists: self.lists.clone(),
            outputs: self.outputs.clone(),
            patch: self.patch.clone(),
        };
        self.with_kept(kept.clone()).recorded(Change::Restored {
            before,
            after: kept,
        })
    }

    /// Puts kept lists, outputs, and patch in place of those of the show
    /// without recording a change, as undo and redo do.  Kept lists without
    /// outputs leave the outputs as they are, since a show keeps one, while
    /// a kept show without instruments has an empty patch.
    pub(in crate::back::workspace) fn with_kept(self, kept: Kept) -> Self {
        let workspace = self.with_lists(kept.lists).with_patch(kept.patch);
        if kept.outputs.is_empty() {
            workspace
        } else {
            workspace.with_outputs(kept.outputs)
        }
    }

    /// Puts `lists` in place of the cue lists without recording a change,
    /// as undo and redo do.  The cues that have gone stop, and new cues get
    /// identities that none of the lists holds.
    fn with_lists(self, lists: Vec<CueList>) -> Self {
        let lists = listed(lists);
        let workspace = Self {
            next_id: next_id(&lists).max(self.next_id),
            lists,
            ..self
        };
        let gone = workspace.active_where(|active| workspace.cue(active.id).is_none());
        gone.into_iter().fold(workspace, Self::stopped)
    }
}
