// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns the seconds that the state column counts down for cue `id`
fn wait_of(workspace: &Workspace, id: u32) -> Option<f64> {
    match phase_of(workspace, id)? {
        Phase::Scheduled { starts_in: wait } | Phase::PreWait { remaining: wait } => Some(wait),
        _ => None,
    }
}

#[test]
fn time_until_a_chained_cue_acts_never_goes_up() {
    let fired = workspace(vec![continuing_after(1, 2.0), pre_waiting(3.0, audio(2))]).apply(GO);
    let (_, waits) = (0..4).fold(
        (fired.clone(), vec![wait_of(&fired, 2)]),
        |(at, waits), _| {
            let next = at.apply(Command::Tick(1.0));
            let wait = wait_of(&next, 2);
            (next, waits.into_iter().chain([wait]).collect())
        },
    );
    let waits: Vec<f64> = waits.into_iter().flatten().collect();
    assert_eq!(waits, [5.0, 4.0, 3.0, 2.0, 1.0]);
}

#[test]
fn a_cue_down_a_chain_by_a_time_typed_starts_at_that_time() {
    let fired = workspace(vec![continuing_after(1, 0.7), audio(2)]).apply(GO);
    assert_eq!(wait_of(&fired, 2), Some(0.7));
}

#[test]
fn a_cue_down_a_chain_of_two_waits_starts_at_their_typed_sum() {
    let fired = workspace(vec![
        continuing_after(1, 0.1),
        continuing_after(2, 0.6),
        audio(3),
    ])
    .apply(GO);
    assert_eq!(wait_of(&fired, 3), Some(0.7));
}
