// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Stage, picture};
use crate::{
    back::{Command, Cue, CueId, Kind, Workspace},
    testing::{fresh, loaded, silent},
};

const GO: Command = Command::Go { list: 0 };

fn cue(id: u32, kind: Kind) -> Cue {
    Cue::new(CueId(id), id.to_string(), kind, "Cue")
        .file("movie.mp4")
        .build()
}

fn start(id: u32, target: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Start, "Start")
        .target(CueId(target))
        .build()
}

/// Returns a show whose cue 1 plays ten seconds of video, with `cues` after
/// it, whose file has loaded
fn show(cues: Vec<Cue>) -> Workspace {
    fresh([vec![cue(1, Kind::Video)], cues].concat()).apply(loaded(1, "movie.mp4", silent(10.0)))
}

#[test]
fn stage_drops_the_picture_of_a_run_that_a_restart_has_replaced() {
    let playing = show(vec![start(2, 1)]).apply(GO);
    let stage = Stage::default().with_pictures(&playing, vec![(CueId(1), picture())]);
    let restarted = playing.apply(GO);
    assert!(restarted.active_of(CueId(1)).is_some());
    let stage = stage.with_pictures(&restarted, Vec::new());
    assert!(stage.picture(CueId(1)).is_none());
}

#[test]
fn picture_that_a_restart_fires_last_lies_over_the_others() {
    let workspace = show(vec![cue(2, Kind::Picture), start(3, 1)])
        .apply(loaded(2, "movie.mp4", silent(10.0)))
        .apply(GO)
        .apply(GO)
        .apply(GO);
    let layers: Vec<CueId> = workspace
        .active()
        .iter()
        .filter(|active| active.shows_picture())
        .map(|active| active.id)
        .collect();
    assert_eq!(layers, [CueId(2), CueId(1)]);
}
