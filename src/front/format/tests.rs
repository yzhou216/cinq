// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod chains;
mod changes;
mod edits;
mod moves;
mod numbers;
mod outputs;
mod playing;
mod standby;
mod targets;

use super::{activity, chain, change, clipped, moving, paused, phase, target};
use crate::{
    back::{
        Advance, Command, Cue, CueId, CueList, Edit, Identity, InstrumentId, Kind, OutputId,
        PatchEdit, Place, Sends, Workspace,
    },
    testing::{fresh, group, loaded, memo, sound},
};

fn told(workspace: &Workspace) -> String {
    let (_, latest) = workspace.latest_change().expect("a command is a change");
    change(workspace, latest).to_string()
}

/// Returns the chain that GO fires from the cue `standby` of the first list,
/// while the outputs `failing` have failed, told whole
fn chained(workspace: &Workspace, standby: u32, failing: &[OutputId]) -> String {
    let cue = workspace.cue(CueId(standby)).expect("it exists");
    chain(workspace, &workspace.lists()[0], cue, failing, usize::MAX)
}
