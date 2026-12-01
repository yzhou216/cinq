// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Builders of the workspaces and loaded media that tests start from

use crate::back::{Command, Cue, CueId, CueList, Kind, Media, workspace::Workspace};

/// Returns a workspace with one list of cues, whose picture files have
/// loaded as pictures and every other file as ten seconds of sound
pub(in crate::back) fn workspace(cues: Vec<Cue>) -> Workspace {
    lists_of(vec![cues])
}

/// Returns a workspace with one list of cues, none of whose files has loaded
pub(crate) fn fresh(cues: Vec<Cue>) -> Workspace {
    Workspace::new(vec![CueList::new("Main", cues)])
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

pub(crate) fn sound(seconds: f32) -> Media {
    Media::Loaded {
        duration: seconds,
        sound: Some(seconds),
        ahead: 0.0,
    }
}

/// Returns the media of a file that plays `seconds` of picture alone
pub(crate) fn silent(seconds: f32) -> Media {
    Media::Loaded {
        duration: seconds,
        sound: None,
        ahead: 0.0,
    }
}

pub(crate) fn loaded(id: u32, file: &str, media: Media) -> Command {
    Command::Loaded {
        cue: CueId(id),
        file: file.to_owned(),
        media,
        seen: None,
    }
}

/// Returns the command that records that the sound file of cue `id` is
/// not found
pub(in crate::back::workspace::tests) fn not_found(id: u32) -> Command {
    loaded(id, "sound.ogg", Media::Failed("file not found".to_owned()))
}
