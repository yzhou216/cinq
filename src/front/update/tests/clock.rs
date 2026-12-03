// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::{Duration, Instant};

use super::{playing, show};
use crate::{
    back::{Active, Command, CueId, Media, Phase, TICK, Workspace},
    front::{App, Message, Report},
    testing::{loaded, sound},
};

#[test]
fn ticks_out_of_order_count_each_moment_once_and_never_turn_the_clock_back() {
    let playing = playing();
    let start = Instant::now();
    let at = |milliseconds| start + Duration::from_millis(milliseconds);
    let (ticked, _) = App {
        last_tick: Some(start),
        ..playing
    }
    .next(Message::Report(Report::Tick(at(50))));
    let (late, _) = ticked.next(Message::Report(Report::Tick(at(20))));
    assert_eq!(late.last_tick, Some(at(50)));
    let (ticked, _) = late.next(Message::Report(Report::Tick(at(75))));
    assert_eq!(ticked.last_tick, Some(at(75)));
    let phase = ticked.workspace.active_of(CueId(1)).map(Active::phase);
    let Some(Phase::Running { remaining }) = phase else {
        panic!("the cue runs, but is {phase:?}");
    };
    assert!(
        (remaining - 9.925).abs() < 1e-9,
        "{remaining} seconds remain"
    );
}

#[test]
fn clock_stops_once_the_output_cannot_play_the_last_running_cue() {
    let app = show(Some(CueId(1)));
    let workspace = [
        loaded(1, "sound.ogg", sound(10.0)),
        loaded(2, "sound.ogg", sound(10.0)),
    ]
    .into_iter()
    .fold(app.workspace, Workspace::apply);
    let (playing, _) = App { workspace, ..app }.next(Message::Go);
    let playing = playing.clocked();
    assert!(playing.last_tick.is_some());
    // Run that the sound output cannot start, which it stops in the same
    // update
    let failed = loaded(
        1,
        "sound.ogg",
        Media::Failed("the device has gone".to_owned()),
    );
    let stopped = App {
        workspace: playing.workspace.apply(failed),
        ..playing
    }
    .clocked();
    assert_eq!(stopped.last_tick, None);
    let before = Instant::now();
    let (gone, _) = stopped.next(Message::Go);
    let started = gone.clocked().last_tick;
    assert!(started.is_some_and(|start| start >= before), "{started:?}");
}

#[test]
fn cue_fired_between_ticks_counts_only_the_time_since_it_fired() {
    let app = show(Some(CueId(1)));
    let workspace = [
        loaded(1, "sound.ogg", sound(10.0)),
        loaded(2, "sound.ogg", sound(10.0)),
    ]
    .into_iter()
    .fold(app.workspace, Workspace::apply);
    let (first, _) = App { workspace, ..app }.next(Message::Go);
    // The last tick lies all but a millisecond of a tick back
    let last = Instant::now() - TICK + Duration::from_millis(1);
    let (second, _) = App {
        last_tick: Some(last),
        ..first
    }
    .next(Message::Go);
    let (ticked, _) = second.next(Message::Report(Report::Tick(last + TICK)));
    let phase = ticked.workspace.active_of(CueId(2)).map(Active::phase);
    let Some(Phase::Running { remaining }) = phase else {
        panic!("the cue runs, but is {phase:?}");
    };
    assert!(remaining > 9.98, "{remaining} seconds remain");
}

#[test]
fn start_cue_fired_between_ticks_counts_only_the_time_since_it_fired() {
    let app = show(Some(CueId(1)));
    let workspace = [
        loaded(1, "sound.ogg", sound(10.0)),
        loaded(2, "sound.ogg", sound(10.0)),
    ]
    .into_iter()
    .fold(app.workspace, Workspace::apply);
    let last = Instant::now() - TICK + Duration::from_millis(1);
    let started = App {
        workspace,
        last_tick: Some(last),
        ..app
    }
    .send(Command::Start(CueId(2)));
    let (ticked, _) = started.next(Message::Report(Report::Tick(last + TICK)));
    let phase = ticked.workspace.active_of(CueId(2)).map(Active::phase);
    let Some(Phase::Running { remaining }) = phase else {
        panic!("the cue runs, but is {phase:?}");
    };
    assert!(remaining > 9.98, "{remaining} seconds remain");
}

#[test]
fn a_stalled_interface_catches_up_in_one_tick_and_a_pause_leaves_no_time_to_count() {
    let start = Instant::now();
    let (stalled, _) = App {
        last_tick: Some(start),
        ..playing()
    }
    .next(Message::Report(Report::Tick(
        start + Duration::from_secs(30),
    )));
    assert!(stalled.workspace.active().is_empty());
    let (paused, _) = playing().next(Message::PauseAll);
    let paused = paused.clocked();
    assert_eq!(paused.last_tick, None);
    let (resumed, _) = paused.next(Message::ResumeAll);
    let before = Instant::now();
    let started = resumed.clocked().last_tick;
    assert!(started.is_some_and(|start| start >= before), "{started:?}");
}
