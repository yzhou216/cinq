// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn following(id: u32) -> Cue {
    Cue {
        advance: Advance::Follow,
        ..group(id)
    }
}

fn continuing_group(id: u32) -> Cue {
    Cue {
        advance: Advance::Continue,
        ..group(id)
    }
}

/// Returns the seconds that the cue list shows left of a run
fn left(workspace: &Workspace, id: u32) -> f64 {
    match phase_of(workspace, id) {
        Some(Phase::Running { remaining }) => remaining,
        other => panic!("cue {id} is {other:?}"),
    }
}

#[test]
fn group_that_follows_does_not_wait_for_a_cue_with_no_file() {
    let fired = workspace(vec![
        following(1),
        pre_waiting(5.0, within(1, audio(2))),
        audio(3),
    ])
    .apply(not_found(2))
    .apply(GO);
    assert_phase(&fired, 3, Phase::Running { remaining: 10.0 });
}

#[test]
fn group_that_follows_does_not_wait_for_a_start_cue_that_cannot_play() {
    let list = workspace(vec![
        following(1),
        pre_waiting(5.0, within(1, start_cue(2, 1))),
        audio(3),
    ]);
    assert_eq!(problems(&list), [(2, Problem::InTarget)]);
    assert_phase(&list.apply(GO), 3, Phase::Running { remaining: 10.0 });
}

#[test]
fn group_shows_the_time_left_of_a_cue_in_it_that_fired_again() {
    let again = workspace(vec![group(1), within(1, audio(2))])
        .apply(GO)
        .apply(Command::Tick(9.0))
        .apply(move_standby(2))
        .apply(GO)
        .apply(Command::Tick(1.5));
    assert_eq!(running(&again), [1, 2]);
    assert!(left(&again, 1) >= left(&again, 2), "{again:?}");
}

#[test]
fn group_shows_the_time_left_of_a_cue_in_it_that_is_paused() {
    let held = workspace(vec![
        continuing_group(1),
        within(1, audio(2)),
        pause_cue(3, 2),
    ])
    .apply(GO)
    .apply(Command::Tick(100.0));
    assert_eq!(running(&held), [1, 2]);
    assert!(left(&held, 1) >= left(&held, 2), "{held:?}");
}

#[test]
fn stopping_the_last_cue_of_a_group_cancels_the_cue_that_waits_for_it() {
    let stopped = workspace(vec![
        Cue {
            post_wait: 4.0.into(),
            ..continuing_group(1)
        },
        within(1, audio(2)),
        audio(3),
    ])
    .apply(GO)
    .apply(Command::Tick(1.0))
    .apply(Command::Stop(CueId(2)));
    assert!(running(&stopped).is_empty());
}

#[test]
fn go_to_cue_in_a_group_moves_standby_into_the_group() {
    let moved = workspace(vec![
        group(1),
        within(1, goto_cue(2, 3)),
        within(1, audio(3)),
        audio(4),
    ])
    .apply(GO);
    assert_eq!(standby(&moved), Some(3));
    let fired = moved.apply(GO);
    assert_eq!(running(&fired), [1, 3]);
    assert_eq!(standby(&fired), Some(4));
}

#[test]
fn go_to_cue_in_a_group_moves_standby_out_of_the_group() {
    let moved = workspace(vec![audio(1), group(2), within(1, goto_cue(3, 1))])
        .apply(move_standby(2))
        .apply(GO);
    assert_eq!(standby(&moved), Some(1));
}

#[test]
fn group_that_follows_does_not_wait_for_a_cue_whose_target_is_gone() {
    let list = workspace(vec![
        following(1),
        pre_waiting(5.0, within(1, stop_cue(2, 9))),
        audio(3),
    ]);
    assert_eq!(problems(&list), [(2, Problem::NoTarget)]);
    assert_phase(&list.apply(GO), 3, Phase::Running { remaining: 10.0 });
}

#[test]
fn group_that_follows_does_not_wait_for_a_devamp_cue_of_a_target_in_another_list() {
    let list = lists_of(vec![
        vec![
            following(1),
            pre_waiting(5.0, within(1, devamp_cue(2, 4))),
            audio(3),
        ],
        vec![audio(4)],
    ]);
    assert!(problems(&list).contains(&(2, Problem::NotLooping)));
    assert_phase(&list.apply(GO), 3, Phase::Running { remaining: 10.0 });
}

#[test]
fn group_that_follows_waits_while_a_cue_in_it_is_paused() {
    let held = workspace(vec![following(1), within(1, audio(2)), audio(3)])
        .apply(GO)
        .held(CueId(2))
        .apply(Command::Tick(100.0));
    assert!(running(&held).contains(&1), "{held:?}");
    assert!(
        matches!(phase_of(&held, 3), Some(Phase::Scheduled { .. })),
        "{:?}",
        phase_of(&held, 3)
    );
}

#[test]
fn group_that_follows_goes_on_counting_when_the_cue_in_it_resumes() {
    let resumed = |seconds| {
        workspace(vec![following(1), within(1, audio(2)), audio(3)])
            .apply(GO)
            .apply(Command::Tick(4.0))
            .held(CueId(2))
            .apply(Command::Tick(100.0))
            .resumed(CueId(2))
            .apply(Command::Tick(seconds))
    };
    assert!(matches!(
        phase_of(&resumed(5.5), 3),
        Some(Phase::Scheduled { .. })
    ));
    assert!(matches!(
        phase_of(&resumed(6.5), 3),
        Some(Phase::Running { .. })
    ));
}
