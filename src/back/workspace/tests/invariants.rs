// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod scenes;

use std::collections::HashSet;

use super::*;
use crate::back::LOUDEST;
use scenes::{Dice, command, show};

fn members(workspace: &Workspace, id: CueId) -> Vec<CueId> {
    workspace
        .lists()
        .iter()
        .flat_map(|list| list.with_members(&[id]))
        .collect()
}

pub(super) fn check_state(after: &Workspace, what: &str) {
    let active = after.active();
    let ids: HashSet<CueId> = active.iter().map(|run| run.id).collect();
    let runs: HashSet<u32> = active.iter().map(|run| run.run).collect();
    assert_eq!(ids.len(), active.len(), "a run for each cue, {what}");
    assert_eq!(runs.len(), active.len(), "a serial for each run, {what}");
    active.iter().for_each(|run| {
        let cue = after
            .cue(run.id)
            .unwrap_or_else(|| panic!("cue gone, {what}"));
        assert!(
            run.level.is_finite() && run.level <= LOUDEST,
            "level, {what}"
        );
        assert!((0.0..=1.0).contains(&run.progress()), "progress, {what}");
        match run.phase() {
            Phase::Scheduled { starts_in: seconds }
            | Phase::PreWait { remaining: seconds }
            | Phase::Running { remaining: seconds } => {
                assert!(seconds.is_finite() && seconds >= 0.0, "time, {what}");
            }
            _ => {}
        }
        let own = members(after, run.id);
        assert!(
            cue.kind != Kind::Group
                || !run.started
                || own.iter().skip(1).any(|member| ids.contains(member)),
            "group that ended still runs, {what}"
        );
    });
    assert!(
        after.ahead().iter().all(|(_, delay)| !delay.is_nan()),
        "ahead, {what}"
    );
    (0..2).for_each(|list| {
        assert!(
            after
                .moving(list)
                .is_none_or(|(_, seconds)| seconds.is_finite()),
            "moving, {what}"
        );
    });
    after.cues().for_each(|cue| {
        let fired = after.firing(cue.id);
        assert!(
            fired.iter().all(|(_, delay)| delay.is_finite()),
            "firing, {what}"
        );
    });
}

fn check_effect(before: &Workspace, command: &Command, after: &Workspace, what: &str) {
    let find = |run: u32| before.active().iter().find(|old| old.run == run);
    match command {
        Command::Tick(seconds) => after.active().iter().for_each(|run| {
            let Some(old) = find(run.run).filter(|old| old.paused == run.paused) else {
                return;
            };
            let expected = if old.paused {
                old.elapsed
            } else {
                old.elapsed + seconds
            };
            assert!((run.elapsed - expected).abs() < 1e-9, "clock, {what}");
        }),
        Command::Panic => after.active().iter().for_each(|run| {
            let group = after.cue(run.id).is_some_and(|cue| cue.kind == Kind::Group);
            assert!(!run.paused && (group || run.panicked()), "panic, {what}");
        }),
        Command::Stop(id) => assert!(
            after
                .active()
                .iter()
                .all(|run| !members(before, *id).contains(&run.id)),
            "stop, {what}"
        ),
        Command::Hold(id) | Command::Resume(id) => after
            .active()
            .iter()
            .filter(|run| members(before, *id).contains(&run.id))
            .for_each(|run| {
                assert_eq!(run.paused, matches!(command, Command::Hold(_)), "{what}");
            }),
        Command::GoTo(id) => after.list_of(*id).into_iter().for_each(|list| {
            assert_eq!(after.lists()[list].standby, Some(*id), "goto, {what}");
        }),
        _ => {}
    }
}

#[test]
fn random_commands_keep_the_runs_of_cues_consistent() {
    (1..=40).for_each(|seed| {
        let mut dice = Dice(seed);
        (0..300).fold(show(), |before, step| {
            let command = command(&mut dice, &before);
            let what = format!("seed {seed} step {step} {command:?}");
            let after = before.clone().apply(command.clone());
            check_state(&after, &what);
            check_effect(&before, &command, &after, &what);
            after
        });
    });
}
