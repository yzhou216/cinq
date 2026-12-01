// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn reached_from_first_two(workspace: &Workspace) -> Vec<(u32, f32)> {
    let fired = [1, 2].map(|id| (workspace.cue(CueId(id)).unwrap(), 0.0));
    workspace
        .reached(fired.to_vec())
        .into_iter()
        .map(|(cue, delay)| (cue.id.0, delay))
        .collect()
}

#[test]
fn cues_ahead_take_in_what_start_cues_fire_with_their_delays() {
    let waiting = pre_waiting(1.0, start_cue(1, 3));
    let workspace = lists_of(vec![
        vec![waiting, audio(2)],
        vec![continuing_after(3, 2.0), audio(4)],
    ]);
    assert_eq!(
        ahead(&workspace),
        [(1, 0.0), (3, 1.0), (4, 3.0), (3, 0.0), (4, 2.0)]
    );
    // Once GO has fired the start cue, its target stays ahead until it acts
    let fired = workspace.apply(GO).apply(Command::Tick(0.5));
    assert_eq!(&ahead(&fired)[..3], [(1, -0.5), (3, 0.5), (4, 2.5)]);
}

#[test]
fn cues_ahead_leave_out_what_a_start_cue_only_resumes() {
    let workspace = workspace(vec![audio(1), start_cue(2, 1), audio(3)])
        .apply(GO)
        .apply(Command::Pause(true));
    assert_eq!(ahead(&workspace), [(2, 0.0)]);
}

#[test]
fn cues_reached_list_what_two_start_cues_fire_together_once() {
    let workspace = lists_of(vec![
        vec![following(start_cue(1, 3)), start_cue(2, 3)],
        vec![audio(3), audio(4)],
    ]);
    let reached: Vec<u32> = reached_from_first_two(&workspace)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(reached, [1, 2, 3]);
}

#[test]
fn cues_reached_keep_the_smallest_delay_of_the_start_cues_that_fire_them() {
    let workspace = lists_of(vec![
        vec![
            pre_waiting(5.0, start_cue(1, 3)),
            pre_waiting(1.0, start_cue(2, 3)),
        ],
        vec![audio(3), audio(4)],
    ]);
    assert_eq!(
        reached_from_first_two(&workspace),
        [(1, 0.0), (2, 0.0), (3, 1.0)]
    );
}

#[test]
fn cues_reached_take_the_smaller_delay_that_a_later_round_gives_them() {
    // Cue 1 reaches cue 5 after its pre-wait of 5, and cue 2 reaches the
    // start cue 3, which reaches cue 5 at once, a round later
    let workspace = lists_of(vec![
        vec![pre_waiting(5.0, start_cue(1, 5)), start_cue(2, 3)],
        vec![start_cue(3, 5)],
        vec![audio(5)],
    ]);
    assert_eq!(
        reached_from_first_two(&workspace),
        [(1, 0.0), (2, 0.0), (5, 0.0), (3, 0.0)]
    );
}

#[test]
fn cues_ahead_follow_a_chain_of_thousands_of_start_cues() {
    // Each start cue fires the next, as a show file may chain them
    let cues = (1..=3000)
        .map(|id| start_cue(id, id + 1))
        .chain([audio(3001)])
        .collect();
    let ahead = ahead(&workspace(cues));
    assert_eq!(ahead.len(), 3001);
    assert!(ahead.iter().all(|&(_, delay)| delay == 0.0));
}
