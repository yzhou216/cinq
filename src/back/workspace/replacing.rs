// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Replacing of a list or of playing cues while the rest of the workspace
//! stays as it is

use super::{Active, Workspace};
use crate::back::{
    CueId, CueList,
    items::{replaced, replaced_where},
};

impl Workspace {
    pub(in crate::back::workspace) fn active_where(
        &self,
        test: impl Fn(&Active) -> bool,
    ) -> Vec<CueId> {
        self.active
            .iter()
            .filter(|active| test(active))
            .map(|active| active.id)
            .collect()
    }

    pub(in crate::back::workspace) fn without_active_where(
        self,
        test: impl Fn(&Active) -> bool,
    ) -> Self {
        Self {
            active: self
                .active
                .into_iter()
                .filter(|active| !test(active))
                .collect(),
            ..self
        }
    }

    pub(in crate::back::workspace) fn with_each_active(
        self,
        change: impl FnMut(Active) -> Active,
    ) -> Self {
        Self {
            active: self.active.into_iter().map(change).collect(),
            ..self
        }
    }

    pub(in crate::back::workspace) fn with_active_where(
        self,
        test: impl Fn(&Active) -> bool,
        change: impl Fn(Active) -> Active,
    ) -> Self {
        self.with_each_active(|active| {
            if test(&active) {
                change(active)
            } else {
                active
            }
        })
    }

    pub(in crate::back::workspace) fn with_list(
        self,
        list: usize,
        change: impl FnOnce(CueList) -> CueList,
    ) -> Self {
        Self {
            lists: replaced(self.lists, list, change),
            ..self
        }
    }

    pub(in crate::back::workspace) fn with_list_of(
        self,
        id: CueId,
        change: impl FnOnce(CueList) -> CueList,
    ) -> Self {
        match self.list_of(id) {
            Some(list) => self.with_list(list, change),
            None => self,
        }
    }

    pub(in crate::back::workspace) fn with_active(
        self,
        id: CueId,
        change: impl FnOnce(Active) -> Active,
    ) -> Self {
        Self {
            active: replaced_where(self.active, |active| active.id == id, change),
            ..self
        }
    }
}
