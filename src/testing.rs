// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shows, cues, and media that the tests of both the back end and the front
//! end build, and the readings that they take of them

use std::iter;

use futures::channel::mpsc;
use itertools::Itertools;
use tempfile::TempDir;

use crate::back::{Command, Cue, CueId, CueList, Found, Kind, Load, Media, Workspace, load_each};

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
    Command::Loaded(vec![found(id, file, media)])
}

/// Returns what reading `file` of cue `id` found, when it found `media`
pub(crate) fn found(id: u32, file: &str, media: Media) -> Found {
    Found {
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

/// Reads every file of `loads` on this thread and returns what reading
/// found, in the order of the cues
pub(crate) fn load_files(loads: Vec<Load>) -> Vec<Found> {
    let (sender, mut receiver) = mpsc::unbounded();
    load_each(loads, sender);
    iter::from_fn(|| receiver.try_recv().ok())
        .flatten()
        .sorted_by_key(|found| found.cue.0)
        .collect()
}

/// Returns the names of the outputs, in order
pub(crate) fn output_names(workspace: &Workspace) -> Vec<&str> {
    workspace
        .outputs()
        .iter()
        .map(|output| output.name.as_str())
        .collect()
}

/// Returns the IDs of the outputs, in order
pub(crate) fn output_ids(workspace: &Workspace) -> Vec<u32> {
    workspace
        .outputs()
        .iter()
        .map(|output| output.id.0)
        .collect()
}

/// Returns the names of the instruments of the patch, in order
pub(crate) fn instrument_names(workspace: &Workspace) -> Vec<&str> {
    workspace
        .patch()
        .iter()
        .map(|instrument| instrument.name.as_str())
        .collect()
}

/// Returns the number of cues of the first list
pub(crate) fn cue_count(workspace: &Workspace) -> usize {
    workspace.lists()[0].cues.len()
}

/// Returns a new temporary directory, which goes once the test drops it
pub(crate) fn temporary() -> TempDir {
    TempDir::new().expect("a temporary directory can be made")
}

/// Command that fires the standby cue of the first list
pub(crate) const GO: Command = Command::Go { list: 0 };

/// Returns a cue of `kind` that acts on the cue `target`
pub(crate) fn control(id: u32, kind: Kind, target: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), kind, "Control")
        .target(CueId(target))
        .build()
}

/// Returns a start cue that starts the cue `target`
pub(crate) fn start_cue(id: u32, target: u32) -> Cue {
    control(id, Kind::Start, target)
}

/// Returns a fade cue that fades cue 1 out over four seconds and stops it
pub(crate) fn fade_out(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Fade, "Fade")
        .target(CueId(1))
        .duration(4.0)
        .build()
}
