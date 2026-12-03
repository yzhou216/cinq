// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{App, Message, Stage, closing, opened, picture};
use crate::{
    back::{Command, Cue, CueId, Kind, Workspace},
    testing::{fresh, loaded, silent},
};

const GO: Command = Command::Go { list: 0 };

fn video(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Video, "Cue")
        .file("movie.mp4")
        .build()
}

/// Returns a fade cue that fades cue 1 out over four seconds and stops it
fn fade_out(id: u32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Fade, "Fade")
        .target(CueId(1))
        .duration(4.0)
        .build()
}

fn show(cues: Vec<Cue>) -> Workspace {
    fresh(cues).apply(loaded(1, "movie.mp4", silent(10.0)))
}

fn opacity(workspace: &Workspace) -> f32 {
    workspace
        .active_of(CueId(1))
        .expect("the cue runs")
        .opacity()
}

#[test]
fn panic_fades_the_picture_out_and_leaves_the_stage_empty() {
    let playing = show(vec![video(1)]).apply(GO);
    let stage = Stage::default().with_pictures(&playing, vec![(CueId(1), picture())]);
    let fading = playing.apply(Command::Panic).apply(Command::Tick(0.5));
    assert!(opacity(&fading) > 0.0 && opacity(&fading) < 1.0);
    let stage = stage.with_pictures(&fading, Vec::new());
    assert!(stage.picture(CueId(1)).is_some());
    let cleared = fading.apply(Command::Tick(1.5));
    assert!(cleared.active().is_empty());
    let stage = stage.with_pictures(&cleared, Vec::new());
    assert!(stage.picture(CueId(1)).is_none());
}

#[test]
fn panic_in_the_middle_of_a_fade_goes_on_from_the_opacity_reached() {
    let fading = show(vec![video(1), fade_out(2)])
        .apply(GO)
        .apply(GO)
        .apply(Command::Tick(2.0));
    let before = opacity(&fading);
    assert!((before - 0.5).abs() < 0.01, "{before}");
    let panicked = fading.apply(Command::Panic);
    assert!(opacity(&panicked) <= before + 1e-6);
    assert!(opacity(&panicked.apply(Command::Tick(0.25))) < before);
}

#[test]
fn cue_that_fires_again_after_a_panic_shows_at_full_opacity() {
    let fading = show(vec![video(1)])
        .apply(GO)
        .apply(Command::Panic)
        .apply(Command::Tick(0.5));
    let again = fading.apply(Command::GoTo(CueId(1))).apply(GO);
    assert_eq!(opacity(&again), 1.0);
}

#[test]
fn closed_stage_window_stops_missing_once_a_panic_has_cleared_the_stage() {
    let (gone, _) = opened().handled(Message::Go);
    let (panicked, _) = closing(gone).handled(Message::Panic);
    let cleared = App {
        workspace: panicked.workspace.apply(Command::Tick(1.5)),
        ..panicked
    };
    assert!(!cleared.stage.missing(&cleared.workspace));
}

#[test]
fn picture_that_arrives_for_a_cue_that_has_stopped_is_not_kept() {
    let playing = show(vec![video(1)]).apply(GO);
    let stopped = playing.apply(Command::Stop(CueId(1)));
    let stage = Stage::default().with_pictures(&stopped, vec![(CueId(1), picture())]);
    assert!(stage.picture(CueId(1)).is_none());
}

#[test]
fn stage_keeps_the_pictures_of_a_video_cue_while_its_window_is_closed() {
    let (gone, _) = opened().handled(Message::Go);
    let stage = gone
        .stage
        .with_pictures(&gone.workspace, vec![(CueId(1), picture())]);
    let closed = closing(App { stage, ..gone });
    let (reopened, _) = closed.toggled_fullscreen();
    assert!(reopened.stage.picture(CueId(1)).is_some());
}
