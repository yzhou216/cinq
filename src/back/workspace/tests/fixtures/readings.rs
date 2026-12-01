// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Readings of a workspace that tests compare against what they expect

use std::path::Path;

use crate::back::{Active, CueId, Phase, Problem, workspace::Workspace};

pub(crate) fn ids(workspace: &Workspace) -> Vec<u32> {
    workspace.lists()[0]
        .cues
        .iter()
        .map(|cue| cue.id.0)
        .collect()
}

pub(crate) fn targets(workspace: &Workspace) -> Vec<(u32, Option<u32>)> {
    workspace.lists()[0]
        .cues
        .iter()
        .map(|cue| (cue.id.0, cue.target.map(|target| target.0)))
        .collect()
}

/// Returns the depths that the rows of the first list show, which a row
/// deeper than the rows above it allow does not keep
pub(in crate::back::workspace::tests) fn depths(workspace: &Workspace) -> Vec<u8> {
    workspace.lists()[0].depths()
}

/// Returns the depth that each cue of the first list holds, whether the
/// rows above it allow it or not
pub(in crate::back::workspace::tests) fn raw_depths(workspace: &Workspace) -> Vec<u8> {
    workspace.lists()[0]
        .cues
        .iter()
        .map(|cue| cue.depth)
        .collect()
}

pub(in crate::back::workspace::tests) fn assert_rows(
    workspace: &Workspace,
    rows: &[u32],
    shown: &[u8],
) {
    assert_eq!(
        (ids(workspace), depths(workspace)),
        (rows.to_vec(), shown.to_vec())
    );
}

pub(in crate::back::workspace::tests) fn standby(workspace: &Workspace) -> Option<u32> {
    workspace.lists()[0].standby.map(|id| id.0)
}

pub(in crate::back::workspace::tests) fn problems(
    workspace: &Workspace,
) -> Vec<(u32, Problem<'_>)> {
    workspace
        .problems()
        .map(|(cue, problem)| (cue.id.0, problem))
        .collect()
}

/// Returns each cue that may fire without the operator, with the seconds
/// until it does
pub(in crate::back::workspace::tests) fn ahead(workspace: &Workspace) -> Vec<(u32, f32)> {
    workspace
        .ahead()
        .into_iter()
        .map(|(cue, delay)| (cue.id.0, delay))
        .collect()
}

/// Returns the cues that GO has fired and that have not finished, in the
/// order that GO fired them
pub(in crate::back::workspace::tests) fn running(workspace: &Workspace) -> Vec<u32> {
    workspace
        .active()
        .iter()
        .map(|active| active.id.0)
        .collect()
}

pub(in crate::back::workspace::tests) fn standby_of(
    workspace: &Workspace,
    list: usize,
) -> Option<u32> {
    workspace.lists()[list].standby.map(|id| id.0)
}

pub(in crate::back::workspace::tests) fn phase_of(workspace: &Workspace, id: u32) -> Option<Phase> {
    workspace.active_of(CueId(id)).map(Active::phase)
}

pub(in crate::back::workspace::tests) fn assert_phase(
    workspace: &Workspace,
    id: u32,
    phase: Phase,
) {
    assert_eq!(phase_of(workspace, id), Some(phase), "cue {id}");
}

pub(in crate::back::workspace::tests) fn level(workspace: &Workspace, id: u32) -> Option<f32> {
    workspace.active_of(CueId(id)).map(|active| active.level)
}

pub(in crate::back::workspace::tests) fn opacity(workspace: &Workspace, id: u32) -> f32 {
    workspace
        .active_of(CueId(id))
        .expect("the cue runs")
        .opacity()
}

pub(in crate::back::workspace::tests) fn shown(workspace: &Workspace) -> String {
    workspace.show(Some(Path::new("/show")))
}

/// Reads the text of a show in `/show`, which must write back as it was
pub(in crate::back::workspace::tests) fn read_back(text: &str) -> Workspace {
    let read = Workspace::from_show(text, "/show").expect("the show reads back");
    assert_eq!(shown(&read), text);
    read
}
