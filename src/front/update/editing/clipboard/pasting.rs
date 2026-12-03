// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pasting cues from the clipboard

use std::collections::{BTreeMap, HashSet};

use super::{Clipped, EMPTY, PASTE_LIMIT, instruments::by_name};
use crate::{
    back::{Command, Cue, CueId, Identity, InstrumentId, Output, Place, Sends},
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
    /// no send plays on the first output, as a cue without sends does.  A
    /// light cue sets the instruments that bear the names of those it set,
    /// without a level whose instrument has no namesake, and none that
    /// another instrument shares a name with, there or in the first show.
    /// The notice counts the sends, targets, and levels dropped.
    pub(in crate::front::update) fn with_pasted(
        self,
        place: fn(CueId) -> Place,
        count: usize,
    ) -> Self {
        let copies = &self.clipboard.cues;
        let elsewhere = self.clipboard.show != self.show.id();
        let identity = if elsewhere {
            Identity::Fresh
        } else {
            Identity::Restored
        };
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
        let (cues, lost): (Vec<Cue>, Vec<[usize; 3]>) = (0..count.min(PASTE_LIMIT))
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
        let dropped = |kind: usize| lost.iter().map(|lost| lost[kind]).sum();
        let told = format::pasted_losses(cues.len(), dropped(0), dropped(1), dropped(2));
        let first = self
            .workspace
            .pasted_ids(&cues, identity)
            .and_then(|ids| ids.first().copied());
        let paste = Command::Paste {
            list: self.navigation.list(),
            cues,
            at: self.selected_here().map_or(Place::End, place),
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

    /// Returns `cue` as it pastes into this show, with the number of sends,
    /// targets, and levels that it lost on the way, `elsewhere` telling that
    /// the clipboard comes from another show, and `kept` holds the cues that
    /// a target may keep, those copied and, in the same show, those it has
    fn adapted(&self, cue: Cue, elsewhere: bool, kept: &HashSet<CueId>) -> (Cue, [usize; 3]) {
        let target = cue.target.filter(|target| kept.contains(target));
        let had = (cue.sends.as_ref().map_or(0, Sends::len), cue.lights.len());
        let sends = match cue.sends {
            Some(sends) if elsewhere && !sends.is_empty() => {
                Some(self.sends_by_name(sends)).filter(|named| !named.is_empty())
            }
            sends => sends,
        };
        let lights = if elsewhere && !cue.lights.is_empty() {
            self.lights_by_name(cue.lights)
        } else {
            cue.lights
        };
        let lost = [
            had.0.saturating_sub(sends.as_ref().map_or(0, Sends::len)),
            usize::from(cue.target.is_some() && target.is_none()),
            had.1.saturating_sub(lights.len()),
        ];
        (
            Cue {
                target,
                sends,
                lights,
                ..cue
            },
            lost,
        )
    }

    /// Returns `lights` of a cue of the show of the clipboard as they set
    /// the instruments of this show of the same names, which no other
    /// instrument of either show bears
    fn lights_by_name(&self, lights: BTreeMap<InstrumentId, f32>) -> BTreeMap<InstrumentId, f32> {
        let here = by_name(self.workspace.patch());
        lights
            .into_iter()
            .filter_map(|(id, level)| {
                let name = self.clipboard.instrument_names.get(&id)?;
                Some((*here.get(name)?, level))
            })
            .collect()
    }

    /// Returns `sends` of a cue of the show of the clipboard as they go to
    /// the outputs of this show of the same names, which are unique there
    fn sends_by_name(&self, sends: Sends) -> Sends {
        sends
            .into_iter()
            .filter_map(|(id, level)| {
                let name = self.clipboard.output_names.get(&id)?;
                let output = Output::named(self.workspace.outputs(), name)?;
                Some((output.id, level))
            })
            .collect()
    }
}
