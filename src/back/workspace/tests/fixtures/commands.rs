// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Builders of the commands that tests apply to a workspace

use crate::back::{Command, Cue, CueId, Edit, Identity, Kind, Place, workspace::Workspace};

pub(in crate::back::workspace::tests) fn add(list: usize, kind: Kind, at: Place) -> Command {
    Command::Add {
        list,
        kind,
        at,
        count: 1,
    }
}

pub(in crate::back::workspace::tests) fn add_row(kind: Kind, at: Place, count: usize) -> Command {
    Command::Add {
        list: 0,
        kind,
        at,
        count,
    }
}

pub(in crate::back::workspace::tests) fn paste(cues: Vec<Cue>, at: Place) -> Command {
    Command::Paste {
        list: 0,
        cues,
        at,
        identity: Identity::Restored,
    }
}

pub(in crate::back::workspace::tests) fn cue_ids(ids: &[u32]) -> Vec<CueId> {
    ids.iter().map(|&id| CueId(id)).collect()
}

/// Returns the target of cue `id`, which is none for a cue that is not there
pub(in crate::back::workspace::tests) fn target_of(
    workspace: &Workspace,
    id: u32,
) -> Option<CueId> {
    workspace.cue(CueId(id)).and_then(|cue| cue.target)
}

pub(in crate::back::workspace::tests) fn collapse(ids: &[u32], collapsed: bool) -> Command {
    Command::Collapse {
        cues: cue_ids(ids),
        collapsed,
    }
}

pub(in crate::back::workspace::tests) fn moving(id: u32, by: isize) -> Command {
    Command::Move { cue: CueId(id), by }
}

pub(in crate::back::workspace::tests) fn edit(id: u32, edit: Edit) -> Command {
    Command::Edit(CueId(id), edit)
}

pub(in crate::back::workspace::tests) fn rename(id: u32, name: &str) -> Command {
    edit(id, Edit::Name(name.to_owned()))
}

pub(in crate::back::workspace::tests) fn delete(ids: &[u32]) -> Command {
    Command::Delete(cue_ids(ids))
}

pub(in crate::back::workspace::tests) fn move_standby_in(list: usize, id: u32) -> Command {
    Command::Standby {
        list,
        cue: Some(CueId(id)),
    }
}

pub(in crate::back::workspace::tests) fn move_standby(id: u32) -> Command {
    move_standby_in(0, id)
}

pub(in crate::back) const GO: Command = Command::Go { list: 0 };

impl Command {
    /// Returns the command that adds `count` outputs at `at`, with no anchor
    pub(crate) fn add_output(at: usize, count: usize) -> Self {
        Self::AddOutput {
            at,
            count,
            anchor: None,
        }
    }
}
