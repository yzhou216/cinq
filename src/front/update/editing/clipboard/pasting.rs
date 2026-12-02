// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pasting cues from the clipboard

use std::collections::HashSet;

use super::{Clipped, EMPTY, PASTE_LIMIT};
use crate::{
    back::{Command, Cue, CueId, Place, Sends, Unlit},
    front::{App, format},
};

impl App {
    /// Pastes the clipboard `count` times in a row next to the selection,
    /// on the side that `place` picks, or at the end of the list without a
    /// selection, and selects the first cue pasted, as far as
    /// [`PASTE_LIMIT`] allows.  An empty clipboard pastes nothing and tells
    /// so.  Another show keeps no target of the cues but those that are
    /// copied with it, which the paste points at their new copies.  There,
    /// each cue sends to the outputs that bear the names of those it sent
    /// to, without a send whose output has no namesake, and a cue left with
    /// no send plays on the first output, as a cue without sends does.  The
    /// notice also counts the light cues there that name instruments which
    /// the patch lacks.
    pub(in crate::front::update) fn with_pasted(
        self,
        place: fn(CueId) -> Place,
        count: usize,
    ) -> Self {
        let copies = &self.clipboard.cues;
        let elsewhere = self.clipboard.show != self.show.id();
        let kept: HashSet<CueId> = copies
            .iter()
            .map(|cue| cue.id)
            .chain(
                (!elsewhere)
                    .then(|| self.workspace.cues().map(|cue| cue.id))
                    .into_iter()
                    .flatten(),
            )
            .collect();
        let (cues, lost): (Vec<Cue>, Vec<(usize, usize)>) = (0..count.min(PASTE_LIMIT))
            .flat_map(|_| copies.iter().cloned())
            .take(PASTE_LIMIT)
            .map(|cue| self.adapted(cue, elsewhere, &kept))
            .unzip();
        if cues.is_empty() {
            return Self {
                notices: self.notices.with_remark(Some(EMPTY)),
                ..self
            };
        }
        let unpatched = cues
            .iter()
            .filter(|cue| {
                elsewhere && matches!(self.workspace.unlit(cue), Some(Unlit::Unpatched(_)))
            })
            .count();
        let told = format::pasted_losses(
            cues.len(),
            lost.iter().map(|lost| lost.0).sum(),
            lost.iter().map(|lost| lost.1).sum(),
            unpatched,
        );
        let first = self
            .workspace
            .pasted_ids(&cues, !elsewhere)
            .and_then(|ids| ids.first().copied());
        let paste = Command::Paste {
            list: self.navigation.list(),
            cues,
            at: self.selected_here().map_or(Place::End, place),
            restore: !elsewhere,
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

    /// Returns `cue` as it pastes into this show, with the number of sends
    /// and of targets that it lost on the way, `elsewhere` telling that the
    /// clipboard comes from another show, and `kept` holds the cues that a
    /// target may keep, those copied and, in the same show, those it has
    fn adapted(&self, cue: Cue, elsewhere: bool, kept: &HashSet<CueId>) -> (Cue, (usize, usize)) {
        let target = cue.target.filter(|target| kept.contains(target));
        let had = cue.sends.as_ref().map_or(0, Sends::len);
        let sends = match cue.sends {
            Some(sends) if elsewhere && !sends.is_empty() => {
                Some(self.sends_by_name(sends)).filter(|named| !named.is_empty())
            }
            sends => sends,
        };
        let lost = (
            had.saturating_sub(sends.as_ref().map_or(0, Sends::len)),
            usize::from(cue.target.is_some() && target.is_none()),
        );
        (
            Cue {
                target,
                sends,
                ..cue
            },
            lost,
        )
    }

    /// Returns `sends` of a cue of the show of the clipboard as they go to
    /// the outputs of this show of the same names, which are unique there
    fn sends_by_name(&self, sends: Sends) -> Sends {
        sends
            .into_iter()
            .filter_map(|(id, level)| {
                let name = self.clipboard.output_names.get(&id)?;
                let output = self
                    .workspace
                    .outputs()
                    .iter()
                    .find(|output| output.name == *name)?;
                Some((output.id, level))
            })
            .collect()
    }
}
