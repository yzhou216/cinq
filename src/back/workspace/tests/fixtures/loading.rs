// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Builders of the workspaces and loaded media that tests start from

use crate::{
    back::{Command, Cue, CueList, Kind, Media, workspace::Workspace},
    testing::{loaded, silent, sound},
};

/// Returns a workspace with one list of cues, whose picture files have
/// loaded as pictures and every other file as ten seconds of sound
pub(in crate::back) fn workspace(cues: Vec<Cue>) -> Workspace {
    lists_of(vec![cues])
}

/// Returns a workspace with a list for each set of cues, loaded as for
/// [`workspace`]
pub(in crate::back::workspace::tests) fn lists_of(lists: Vec<Vec<Cue>>) -> Workspace {
    let workspace = Workspace::new(
        lists
            .into_iter()
            .enumerate()
            .map(|(index, cues)| match index {
                0 => CueList::new("Main", cues),
                _ => CueList::new(format!("List {}", index + 1), cues),
            })
            .collect(),
    );
    let loads: Vec<Command> = workspace
        .unloaded()
        .map(|cue| {
            let media = match cue.kind {
                Kind::Picture => silent(0.0),
                _ => sound(10.0),
            };
            loaded(cue.id.0, &cue.file, media)
        })
        .collect();
    loads.into_iter().fold(workspace, Workspace::apply)
}

/// Returns the command that records that the sound file of cue `id` is
/// not found
pub(in crate::back::workspace::tests) fn not_found(id: u32) -> Command {
    loaded(id, "sound.ogg", Media::Failed("file not found".to_owned()))
}
