// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a copied cue keeps as it pastes: a target that the paste can keep,
//! and, in another show, the sends and light levels whose outputs and
//! instruments bear the names there that they bore where it was copied

use std::collections::{BTreeMap, HashSet};

use crate::back::{Cue, CueId, Instrument, InstrumentId, Output, OutputId, Sends, Workspace};

/// Names of the outputs and instruments of a show, by identity, which the
/// sends and light levels of cues copied from it go by in another show,
/// since the identity of an output is its place in a show file and that of
/// an instrument counts from one in each show
#[derive(Debug, Clone, Default)]
pub struct Names {
    outputs: BTreeMap<OutputId, String>,
    /// Names of the instruments that bear a name no other instrument bears
    instruments: BTreeMap<InstrumentId, String>,
}

/// What a cue lost as it pasted: the sends whose output has no namesake, the
/// target that the paste could not keep, and the levels whose instrument
/// has no namesake
#[derive(Debug, Clone, Copy)]
pub struct Losses {
    pub sends: usize,
    pub targets: usize,
    pub levels: usize,
}

impl Workspace {
    /// Returns the names of the outputs and instruments of the show, which a
    /// copy of its cues keeps for a paste into another show
    pub fn names(&self) -> Names {
        Names {
            outputs: self
                .outputs()
                .iter()
                .map(|output| (output.id, output.name.clone()))
                .collect(),
            instruments: by_name(self.patch())
                .into_iter()
                .map(|(name, id)| (id, name))
                .collect(),
        }
    }

    /// Returns each of `copies` as it pastes into the show, with what it lost
    /// on the way, where `from` holds the names of the show that they were
    /// copied from, if that is another show.  Another show keeps no target of
    /// the cues but those that are copied with them.  There, each cue sends to
    /// the outputs that bear the names of those it sent to, without a send
    /// whose output has no namesake, and a cue left with no send plays on the
    /// first output, as a cue without sends does.  A light cue sets the
    /// instruments that bear the names of those it set, without a level whose
    /// instrument has no namesake, and none that another instrument shares a
    /// name with, there or in the first show.
    pub fn adapted(&self, copies: &[Cue], from: Option<&Names>) -> Vec<(Cue, Losses)> {
        let kept: HashSet<CueId> = copies
            .iter()
            .map(|cue| cue.id)
            .chain(
                from.is_none()
                    .then(|| self.cues().map(|cue| cue.id))
                    .into_iter()
                    .flatten(),
            )
            .collect();
        copies
            .iter()
            .map(|cue| self.adapted_cue(cue.clone(), from, &kept))
            .collect()
    }

    /// Returns `cue` as it pastes into the show, with what it lost on the
    /// way, where `kept` holds the cues that a target may keep, those copied
    /// and, in the same show, those it has
    fn adapted_cue(&self, cue: Cue, from: Option<&Names>, kept: &HashSet<CueId>) -> (Cue, Losses) {
        let target = cue.target.filter(|target| kept.contains(target));
        let had = (cue.sends.as_ref().map_or(0, Sends::len), cue.lights.len());
        let sends = match (cue.sends, from) {
            (Some(sends), Some(names)) if !sends.is_empty() => {
                Some(self.sends_by_name(sends, names)).filter(|named| !named.is_empty())
            }
            (sends, _) => sends,
        };
        let lights = match from {
            Some(names) if !cue.lights.is_empty() => self.lights_by_name(cue.lights, names),
            _ => cue.lights,
        };
        let losses = Losses {
            sends: had.0.saturating_sub(sends.as_ref().map_or(0, Sends::len)),
            targets: usize::from(cue.target.is_some() && target.is_none()),
            levels: had.1.saturating_sub(lights.len()),
        };
        (
            Cue {
                target,
                sends,
                lights,
                ..cue
            },
            losses,
        )
    }

    /// Returns `lights` of a cue of the show that bore `names` as they set
    /// the instruments of this show of the same names, which no other
    /// instrument of either show bears
    fn lights_by_name(
        &self,
        lights: BTreeMap<InstrumentId, f32>,
        names: &Names,
    ) -> BTreeMap<InstrumentId, f32> {
        let here = by_name(self.patch());
        lights
            .into_iter()
            .filter_map(|(id, level)| {
                let name = names.instruments.get(&id)?;
                Some((*here.get(name)?, level))
            })
            .collect()
    }

    /// Returns `sends` of a cue of the show that bore `names` as they go to
    /// the outputs of this show of the same names, which are unique there
    fn sends_by_name(&self, sends: Sends, names: &Names) -> Sends {
        sends
            .into_iter()
            .filter_map(|(id, level)| {
                let name = names.outputs.get(&id)?;
                let output = Output::named(self.outputs(), name)?;
                Some((output.id, level))
            })
            .collect()
    }
}

/// Returns the instruments of `patch` that bear a name no other instrument
/// bears, by that name as the operator reads it, since the identity of an
/// instrument counts from one in each show and says nothing across shows
fn by_name(patch: &[Instrument]) -> BTreeMap<String, InstrumentId> {
    let named = patch.iter().fold(
        BTreeMap::<String, Vec<InstrumentId>>::new(),
        |mut named, instrument| {
            named
                .entry(instrument.to_string())
                .or_default()
                .push(instrument.id);
            named
        },
    );
    named
        .into_iter()
        .filter_map(|(name, ids)| match ids[..] {
            [id] => Some((name, id)),
            _ => None,
        })
        .collect()
}
