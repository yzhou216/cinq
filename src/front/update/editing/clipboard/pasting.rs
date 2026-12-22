// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pasting cues from the clipboard

use super::{Clipped, EMPTY, PASTE_LIMIT};
use crate::{
    back::{Command, Cue, Identity, Losses},
    front::{App, Side, format},
};

impl App {
    /// Pastes the clipboard `count` times in a row on `side` of the
    /// selection, or at the end of the list without a selection, and selects
    /// the first cue pasted, as far as
    /// [`PASTE_LIMIT`] allows.  An empty clipboard pastes nothing and tells
    /// so.  The back end adapts the cues to the show, which keeps no target
    /// of them but those copied with them where they come from another show,
    /// and finds their outputs and instruments there by name.  The notice
    /// counts the sends, targets, and levels dropped.
    pub(in crate::front::update) fn with_pasted(self, side: Side, count: usize) -> Self {
        let elsewhere = self.clipboard.show != self.show.id();
        let identity = if elsewhere {
            Identity::Fresh
        } else {
            Identity::Restored
        };
        let adapted = self.workspace.adapted(
            &self.clipboard.cues,
            elsewhere.then_some(&self.clipboard.names),
        );
        let (cues, losses): (Vec<Cue>, Vec<Losses>) = (0..count.min(PASTE_LIMIT))
            .flat_map(|_| adapted.iter().cloned())
            .take(PASTE_LIMIT)
            .unzip();
        if cues.is_empty() {
            return Self {
                notices: self.notices.with_remark(Some(EMPTY)),
                ..self
            };
        }
        let told = format::pasted_losses(
            cues.len(),
            losses.iter().map(|lost| lost.sends).sum(),
            losses.iter().map(|lost| lost.targets).sum(),
            losses.iter().map(|lost| lost.levels).sum(),
        );
        let first = self
            .workspace
            .pasted_ids(&cues, identity)
            .and_then(|ids| ids.first().copied());
        let paste = Command::Paste {
            list: self.navigation.list(),
            cues,
            at: side.place(self.selected_here()),
            identity,
        };
        let app = self.send(paste).showing(first, None);
        Self {
            notices: app.notices.with_clipped(told.map(|told| Clipped {
                told,
                cut: true,
                silent: false,
            })),
            ..app
        }
    }
}
