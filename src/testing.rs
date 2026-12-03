// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shows, cues, and media that the tests of both the back end and the front
//! end build, and the readings that they take of them

use std::iter;

use futures::channel::mpsc;
use itertools::Itertools;

use crate::back::{Command, Cue, CueId, CueList, Kind, Load, Media, Workspace, load_each};

/// Returns a workspace with one list of cues, none of whose files has loaded
pub(crate) fn fresh(cues: Vec<Cue>) -> Workspace {
    Workspace::new(vec![CueList::new("Main", cues)])
}

/// Returns the media of a file that plays `seconds` of sound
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

/// Returns the command that records that `file` of cue `id` has loaded as
/// `media`
pub(crate) fn loaded(id: u32, file: &str, media: Media) -> Command {
    Command::Loaded {
        cue: CueId(id),
        file: file.to_owned(),
        media,
        seen: None,
    }
}

/// Returns the IDs of the cues of the first list, in order
pub(crate) fn ids(workspace: &Workspace) -> Vec<u32> {
    workspace.lists()[0]
        .cues
        .iter()
        .map(|cue| cue.id.0)
        .collect()
}

/// Returns the ID and the target of each cue of the first list, in order
pub(crate) fn targets(workspace: &Workspace) -> Vec<(u32, Option<u32>)> {
    workspace.lists()[0]
        .cues
        .iter()
        .map(|cue| (cue.id.0, cue.target.map(|target| target.0)))
        .collect()
}

/// Returns an audio cue of the file `sound.ogg`
pub(crate) fn audio(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Audio, "Sound")
        .file("sound.ogg")
        .build()
}

/// Returns a video cue of the file `movie.mp4`
pub(crate) fn video(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Video, "Movie")
        .file("movie.mp4")
        .build()
}

/// Returns a memo cue
pub(crate) fn memo(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Memo, "Note").build()
}

/// Returns a group cue
pub(crate) fn group(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Group, "Group").build()
}

/// Reads every file of `loads` on this thread and returns the commands
/// that record what reading found, in the order of the cues
pub(crate) fn load_files(loads: Vec<Load>) -> Vec<Command> {
    let (sender, mut receiver) = mpsc::unbounded();
    load_each(loads, sender);
    iter::from_fn(|| receiver.try_recv().ok())
        .flatten()
        .sorted_by_key(|command| match command {
            Command::Loaded { cue, .. } => cue.0,
            _ => 0,
        })
        .collect()
}
