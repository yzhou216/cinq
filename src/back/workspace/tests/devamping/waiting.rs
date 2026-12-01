// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::Shown;

#[test]
fn target_in_its_pre_wait_plays_through_its_loop_once_and_goes_on() {
    let waiting = workspace(vec![pre_waiting(4.0, vamp(1)), devamp_cue(2, 1)])
        .apply(GO)
        .apply(Command::Tick(1.0))
        .apply(GO);
    assert_eq!(phase(&waiting), Phase::PreWait { remaining: 3.0 });
    assert_eq!(released(&waiting), Some(6.0));
    let playing = waiting.apply(Command::Tick(3.0));
    assert_eq!(phase(&playing), Phase::Running { remaining: 10.0 });
}

#[test]
fn target_waiting_in_its_chain_plays_through_its_loop_once_and_goes_on() {
    let waiting = workspace(vec![continuing_after(1, 5.0), vamp(2), devamp_cue(3, 2)])
        .apply(GO)
        .apply(Command::Tick(1.0))
        .apply(GO);
    let vamp = waiting.active_of(CueId(2)).expect("the vamp waits");
    assert_eq!(vamp.phase(), Phase::Scheduled { starts_in: 4.0 });
    let playing = waiting.apply(Command::Tick(4.0));
    let vamp = playing.active_of(CueId(2)).expect("the vamp plays");
    assert_eq!(vamp.phase(), Phase::Running { remaining: 10.0 });
    let ending = playing.apply(Command::Tick(9.75));
    assert!(ending.active_of(CueId(2)).is_some());
    assert!(
        ending
            .apply(Command::Tick(0.25))
            .active_of(CueId(2))
            .is_none()
    );
}

#[test]
fn target_with_no_run_is_left_alone() {
    let missed = workspace(vec![vamp(1), devamp_cue(2, 1)])
        .apply(move_standby(2))
        .apply(GO);
    assert!(missed.active().is_empty());
    let later = missed.apply(move_standby(1)).apply(GO);
    assert_eq!(phase(&later), Phase::Looping);
    assert_eq!(released(&later), None);
    assert_eq!(phase(&later.apply(Command::Tick(100.0))), Phase::Looping);
}

#[test]
fn second_devamp_keeps_the_pass_that_the_first_chose() {
    let twice = workspace(vec![vamp(1), devamp_cue(2, 1), devamp_cue(3, 1)])
        .apply(GO)
        .apply(Command::Tick(3.0))
        .apply(GO)
        .apply(Command::Tick(2.75));
    assert_eq!(phase(&twice), Phase::Running { remaining: 4.25 });
    let again = twice.apply(GO);
    assert_eq!(released(&again), Some(6.0));
    assert_eq!(phase(&again), Phase::Running { remaining: 4.25 });
}

#[test]
fn firing_the_target_again_starts_a_run_that_loops_again() {
    let again = vamping(3.0)
        .apply(GO)
        .apply(Command::Tick(1.0))
        .apply(move_standby(1))
        .apply(GO);
    assert_eq!(phase(&again), Phase::Looping);
    assert_eq!(released(&again), None);
    assert_eq!(phase(&again.apply(Command::Tick(50.0))), Phase::Looping);
}

#[test]
fn cue_that_loops_starts_no_cue_by_auto_follow_devamped_or_not() {
    let followed = workspace(vec![following(vamp(1)), audio(2), devamp_cue(3, 1)])
        .apply(GO)
        .apply(move_standby(3))
        .apply(Command::Tick(3.0))
        .apply(GO);
    assert_eq!(running(&followed), [1]);
    let ended = followed.apply(Command::Tick(10.0));
    assert!(ended.active().is_empty());
}

#[test]
fn devamp_cue_lets_a_video_that_loops_go_on_with_its_picture() {
    let movie = Cue {
        kind: Kind::Video,
        file: "movie.mp4".to_owned(),
        ..vamp(1)
    };
    let devamped = workspace(vec![movie, devamp_cue(2, 1)])
        .apply(GO)
        .apply(Command::Tick(3.0))
        .apply(GO);
    let active = devamped.active_of(CueId(1)).expect("the movie plays on");
    assert_eq!(active.phase(), Phase::Running { remaining: 7.0 });
    let released = match active.shown() {
        Some(Shown::Clip(clip)) => clip.looping.and_then(|section| section.released),
        _ => None,
    };
    assert_eq!(released, Some(6.0));
}
