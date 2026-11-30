// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn start_cue_in_the_group_that_it_starts_cannot_play() {
    let list = |depth| {
        workspace(vec![
            group(1),
            within(1, group(2)),
            within(depth, start_cue(3, 1)),
            within(2, audio(4)),
        ])
    };
    // At the depth of the group's cues, and deeper
    for depth in [1, 2] {
        let list = list(depth);
        assert_eq!(problems(&list), [(3, Problem::InTarget)]);
        assert_eq!(
            Problem::InTarget.to_string(),
            "lies in the group that it starts"
        );
        let fired = list.apply(GO);
        assert!(!running(&fired).contains(&3), "GO skips the start cue");
    }
    let outside = workspace(vec![group(1), within(1, audio(2)), start_cue(3, 1)]);
    assert_eq!(problems(&outside), []);
}

#[test]
fn stop_pause_and_go_to_cues_may_lie_in_their_own_group() {
    let workspace = workspace(vec![
        group(1),
        within(1, stop_cue(2, 1)),
        within(1, pause_cue(3, 1)),
        within(1, goto_cue(4, 1)),
    ]);
    assert_eq!(workspace.problems().count(), 0);
}

#[test]
fn the_cues_that_cannot_play_are_those_that_each_cue_reports_of_itself() {
    let workspace = lists_of(vec![
        vec![
            group(1),
            within(1, start_cue(2, 1)),
            within(1, audio(3)),
            start_cue(4, 1),
            stop_cue(5, 3),
            start_cue(6, 9),
            Cue::new(CueId(7), "7", Kind::Start, "Start").build(),
            goto_cue(8, 12),
        ],
        // A start cue of another list that aims at a group lies in no group of it
        vec![start_cue(10, 1), within(0, group(11)), audio(12)],
    ]);
    let each: Vec<_> = workspace
        .cues()
        .filter_map(|cue| workspace.problem(cue).map(|problem| (cue.id, problem)))
        .collect();
    let among: Vec<_> = workspace
        .lists()
        .iter()
        .flat_map(|list| {
            let groups = list.groups();
            list.cues
                .iter()
                .filter_map(|cue| {
                    workspace
                        .problem_in(&groups, cue)
                        .map(|problem| (cue.id, problem))
                })
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(among, each);
    let all: Vec<_> = workspace
        .problems()
        .map(|(cue, problem)| (cue.id, problem))
        .collect();
    assert_eq!(all, each);
    let told: Vec<u32> = all.iter().map(|(id, _)| id.0).collect();
    assert_eq!(told, [2, 6, 7]);
}
