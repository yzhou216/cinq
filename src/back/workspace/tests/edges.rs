// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn untargeted_fade(id: u32, depth: u8) -> Cue {
    Cue {
        depth,
        ..Cue::new(CueId(id), id.to_string(), Kind::Fade, "Fade").build()
    }
}

fn shorter(seconds: f32, cue: Cue) -> Cue {
    Cue {
        end: seconds.into(),
        ..cue
    }
}

#[test]
fn chain_delay_stays_finite_where_the_waits_add_past_the_range_of_f32() {
    let huge = Cue {
        pre_wait: 3e38_f32.into(),
        post_wait: 3e38_f32.into(),
        ..continuing(1)
    };
    let workspace = workspace(vec![huge, audio(2)]);
    let delays: Vec<f32> = workspace
        .next_go(&workspace.lists()[0])
        .map(|(_, delay)| delay)
        .collect();
    assert!(delays.iter().all(|delay| delay.is_finite()), "{delays:?}");
}

#[test]
fn group_lasts_as_long_as_the_cues_that_play_in_it() {
    let cues = vec![
        Cue {
            advance: Advance::Follow,
            ..group(1)
        },
        within(1, shorter(3.0, audio(2))),
        untargeted_fade(3, 1),
        audio(4),
    ];
    let fired = workspace(cues).apply(GO);
    assert_eq!(running(&fired), [1, 2, 4]);
    assert_phase(&fired, 1, Phase::Running { remaining: 3.0 });
    assert_phase(&fired, 4, Phase::Scheduled { starts_in: 3.0 });
}

#[test]
fn group_shows_a_time_left_once_its_looping_cue_has_been_let_go() {
    let devamped = workspace(vec![group(1), within(1, vamp(2)), devamp_cue(3, 2)])
        .apply(GO)
        .apply(Command::Tick(3.0))
        .apply(GO);
    assert_phase(&devamped, 2, Phase::Running { remaining: 7.0 });
    assert_ne!(phase_of(&devamped, 1), Some(Phase::Endless));
}

#[test]
fn group_in_a_group_shows_a_time_left_once_the_looping_cue_has_been_let_go() {
    let devamped = workspace(vec![
        group(1),
        within(1, group(2)),
        within(2, vamp(3)),
        devamp_cue(4, 3),
    ])
    .apply(GO)
    .apply(Command::Tick(3.0))
    .apply(GO);
    assert_phase(&devamped, 2, Phase::Running { remaining: 7.0 });
    assert_phase(&devamped, 1, Phase::Running { remaining: 7.0 });
}

#[test]
fn group_stays_endless_while_another_cue_in_it_never_ends() {
    let devamped = workspace(vec![
        group(1),
        within(1, vamp(2)),
        within(1, picture(3)),
        devamp_cue(4, 2),
    ])
    .apply(GO)
    .apply(Command::Tick(3.0))
    .apply(GO);
    assert_phase(&devamped, 1, Phase::Endless);
}

#[test]
fn stopping_the_only_cue_of_a_group_that_follows_cancels_the_cue_after_it() {
    let cues = vec![
        Cue {
            advance: Advance::Follow,
            ..group(1)
        },
        within(1, audio(2)),
        audio(3),
    ];
    let stopped = workspace(cues)
        .apply(GO)
        .apply(Command::Tick(1.0))
        .apply(Command::Stop(CueId(2)));
    assert!(stopped.active().is_empty(), "{:?}", running(&stopped));
}

#[test]
fn devamp_after_ten_hours_of_looping_leaves_at_the_next_pass_end() {
    let devamped = workspace(vec![vamp(1), devamp_cue(2, 1)])
        .apply(GO)
        .apply(Command::Tick(36000.0))
        .apply(GO);
    let active = devamped.active_of(CueId(1)).expect("the vamp plays on");
    assert_eq!(active.phase(), Phase::Running { remaining: 6.0 });
}

#[test]
fn fade_of_no_duration_takes_its_level_at_once_and_ends() {
    let instant = Cue {
        duration: 0.0.into(),
        ..fade_under(2)
    };
    let faded = workspace(vec![audio(1), instant]).apply(GO).apply(GO);
    assert_eq!(running(&faded), [1]);
    assert_eq!(level(&faded, 1), Some(-18.0));
    assert_eq!(faded.active_of(CueId(1)).unwrap().fade, None);
}

#[test]
fn fade_out_of_no_duration_stops_its_target_at_once() {
    let instant = Cue {
        duration: 0.0.into(),
        ..fade_out(2)
    };
    let faded = workspace(vec![audio(1), instant]).apply(GO).apply(GO);
    assert!(faded.active().is_empty());
}

#[test]
fn start_cue_that_acts_late_fires_its_cues_as_far_along_as_it_is_late() {
    let start = pre_waiting(2.0, start_cue(1, 2));
    let late = workspace(vec![start, continuing_after(2, 5.0), audio(3)])
        .apply(GO)
        .apply(Command::Tick(2.5));
    assert_phase(&late, 2, Phase::Running { remaining: 9.5 });
    assert_phase(&late, 3, Phase::Scheduled { starts_in: 4.5 });
    assert_eq!(standby(&late), Some(2));
}
