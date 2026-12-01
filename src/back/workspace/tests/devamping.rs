// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod waiting;

use super::*;
use crate::back::cue::Seconds;

/// Returns a show whose vamp has played for `played` seconds, with a devamp
/// cue for it up next
fn vamping(played: f64) -> Workspace {
    workspace(vec![vamp(1), devamp_cue(2, 1)])
        .apply(GO)
        .apply(Command::Tick(played))
}

/// Returns the seconds of the clip of cue 1 at which its sound is to leave
/// its loop, once a devamp cue has let it go on
fn released(workspace: &Workspace) -> Option<f64> {
    let active = workspace.active_of(CueId(1)).expect("the vamp plays on");
    active
        .sound()
        .or(active.pending())
        .and_then(|clip| clip.looping)
        .and_then(|section| section.released)
}

fn phase(workspace: &Workspace) -> Phase {
    workspace
        .active_of(CueId(1))
        .expect("the vamp plays on")
        .phase()
}

#[test]
fn devamp_lets_a_loop_play_on_to_its_end_from_the_end_of_the_pass_under_way() {
    let workspace = vamping(3.0).apply(GO);
    assert_eq!(phase(&workspace), Phase::Running { remaining: 7.0 });
    let ending = workspace.apply(Command::Tick(6.9));
    assert!(ending.active_of(CueId(1)).is_some());
    assert!(ending.apply(Command::Tick(0.2)).active().is_empty());
}

#[test]
fn devamp_leaves_at_the_first_end_of_a_pass_that_lies_more_than_the_notice_ahead() {
    // Loop runs from 2 to 6 seconds, so a pass ends at 6, 10, and 14, and
    // the clip then plays the 4 seconds from the loop end to its own
    let rows = [
        (0.0, 6.0),
        (3.0, 6.0),
        (5.25, 6.0),
        (5.5, 10.0),
        (5.75, 10.0),
        (7.0, 10.0),
        (9.25, 10.0),
        (9.5, 14.0),
    ];
    rows.into_iter().for_each(|(played, leaves)| {
        let devamped = vamping(played).apply(GO);
        assert_eq!(released(&devamped), Some(leaves), "after {played}");
        let remaining = leaves + 4.0 - played;
        assert_eq!(
            phase(&devamped),
            Phase::Running { remaining },
            "after {played}"
        );
    });
}

#[test]
fn loop_that_ends_with_the_clip_ends_the_run_at_the_end_of_the_pass() {
    let to_the_end = Cue {
        loop_end: Seconds::default(),
        ..vamp(1)
    };
    let devamped = |played| {
        workspace(vec![to_the_end.clone(), devamp_cue(2, 1)])
            .apply(GO)
            .apply(Command::Tick(played))
            .apply(GO)
    };
    // Loop runs from 2 to 10 seconds, so a pass ends at 10 and 18
    let near = devamped(3.0);
    assert_eq!(phase(&near), Phase::Running { remaining: 7.0 });
    assert_eq!(near.clone().apply(Command::Tick(6.9)).active().len(), 1);
    assert!(near.apply(Command::Tick(7.0)).active().is_empty());
    let late = devamped(9.75);
    assert_eq!(phase(&late), Phase::Running { remaining: 8.25 });
    assert!(late.apply(Command::Tick(8.25)).active().is_empty());
}

#[test]
fn paused_target_leaves_at_the_end_of_the_pass_after_the_point_where_it_is_paused() {
    let held = |played| {
        workspace(vec![
            vamp(1),
            pause_cue(2, 1),
            devamp_cue(3, 1),
            start_cue(4, 1),
        ])
        .apply(GO)
        .apply(Command::Tick(played))
        .apply(GO)
        .apply(GO)
    };
    let near = held(5.25);
    assert!(near.active_of(CueId(1)).unwrap().paused);
    assert_eq!(phase(&near), Phase::Running { remaining: 4.75 });
    let waiting = near.apply(Command::Tick(30.0));
    assert_eq!(phase(&waiting), Phase::Running { remaining: 4.75 });
    let resumed = waiting.apply(GO);
    assert!(!resumed.active_of(CueId(1)).unwrap().paused);
    assert_eq!(resumed.clone().apply(Command::Tick(4.5)).active().len(), 1);
    assert!(resumed.apply(Command::Tick(4.75)).active().is_empty());
    let late = held(5.5);
    assert_eq!(phase(&late), Phase::Running { remaining: 8.5 });
}
