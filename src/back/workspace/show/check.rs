// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What keeps a show file from opening

use itertools::Itertools;

use crate::back::{
    LEVELS, LOUDEST, PERCENT, SILENCE, Workspace,
    patch::{ADDRESSES, UNIVERSES, addressable},
};

/// Returns why `workspace` cannot open as a show, the first of: a shared
/// identity of cues or of instruments, a level that no cue could play at, an
/// address that no instrument could have, or a light level outside 0 to 100
/// percent
pub(super) fn problem(workspace: &Workspace) -> Option<String> {
    duplicate_cue(workspace)
        .or_else(|| unplayable_cue(workspace))
        .or_else(|| twin_instrument(workspace))
        .or_else(|| unaddressable_instrument(workspace))
        .or_else(|| unlit_cue(workspace))
}

fn duplicate_cue(workspace: &Workspace) -> Option<String> {
    workspace
        .cues()
        .map(|cue| cue.id.0)
        .duplicates()
        .next()
        .map(|id| format!("more than one cue has the id {id}"))
}

fn unplayable_cue(workspace: &Workspace) -> Option<String> {
    workspace
        .cues()
        .find(|cue| cue.kind.has_level() && !LEVELS.contains(&cue.level))
        .map(|cue| {
            format!(
                "the cue with the id {} has the level {} dB, which is not between {SILENCE} and \
                 {LOUDEST} dB",
                cue.id.0, cue.level
            )
        })
}

fn twin_instrument(workspace: &Workspace) -> Option<String> {
    workspace
        .patch
        .iter()
        .map(|instrument| instrument.id.0)
        .duplicates()
        .next()
        .map(|id| format!("more than one instrument has the id {id}"))
}

fn unaddressable_instrument(workspace: &Workspace) -> Option<String> {
    workspace
        .patch
        .iter()
        .find(|instrument| !addressable(instrument.universe, instrument.address))
        .map(|instrument| {
            format!(
                "the instrument with the id {} has the address {}/{}, which is not in a universe \
                 from {} to {} at an address from {} to {}",
                instrument.id.0,
                instrument.universe,
                instrument.address,
                UNIVERSES.start(),
                UNIVERSES.end(),
                ADDRESSES.start(),
                ADDRESSES.end()
            )
        })
}

fn unlit_cue(workspace: &Workspace) -> Option<String> {
    workspace
        .cues()
        .find(|cue| cue.lights.values().any(|level| !PERCENT.contains(level)))
        .map(|cue| {
            format!(
                "the cue with the id {} has a light level that is not between 0 and 100 percent",
                cue.id.0
            )
        })
}
