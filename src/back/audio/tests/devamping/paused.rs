// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Pauses the run before step `from` and resumes it before step `to`
fn paused(from: usize, to: usize) -> impl Fn(usize, Workspace) -> Workspace {
    move |index, workspace| match index {
        step if step == from => workspace.apply(Command::Pause(true)),
        step if step == to => workspace.apply(Command::Pause(false)),
        _ => workspace,
    }
}

#[test]
fn a_run_paused_inside_its_loop_holds_its_sound_and_goes_on_round_it_when_resumed() {
    let (directory, workspace) = vamp(RATE, 2.5, (0.5, 1.5), 0.0);
    let (_, seen) = Rig::start(&directory, workspace).run(200, paused(30, 70));
    assert_eq!(
        seen[40].position, seen[60].position,
        "the sound holds still"
    );
    assert_eq!(wraps(&seen), 3, "160 steps of 25 ms go round three times");
    let played = seen.last().and_then(|seen| seen.played).expect("it plays");
    assert!((played - 4.0).abs() < 0.06, "{played}");
    assert!(seen.iter().all(|seen| seen.heard && !seen.cut));
}

#[test]
fn a_run_devamped_while_paused_leaves_its_loop_when_resumed_and_plays_to_its_end() {
    let (directory, workspace) = vamp(RATE, 2.5, (0.5, 1.5), 0.0);
    let act = |index, workspace: Workspace| paused(20, 40)(index, go_at(25)(index, workspace));
    let (rig, seen) = Rig::start(&directory, workspace).run(160, act);
    assert_eq!(wraps(&seen), 0, "it plays on from where it was paused");
    assert!(
        seen.iter()
            .all(|seen| seen.position <= 2.5 + 1e-6 && !seen.cut)
    );
    assert!(rig.workspace.active_of(CueId(1)).is_none(), "the run ends");
    assert!(!seen.last().expect("the test steps").heard);
}

#[test]
fn a_run_devamped_near_a_pass_end_while_paused_goes_round_once_more_when_resumed() {
    let (directory, workspace) = vamp(RATE, 2.5, (0.5, 1.5), 0.0);
    let act = |index, workspace: Workspace| paused(56, 70)(index, go_at(60)(index, workspace));
    let (rig, seen) = Rig::start(&directory, workspace).run(200, act);
    assert_eq!(wraps(&seen), 1, "the pass end at 1.5, and 2.5 is the last");
    assert!(
        seen.iter()
            .all(|seen| seen.position <= 2.5 + 1e-6 && !seen.cut)
    );
    assert!(rig.workspace.active_of(CueId(1)).is_none(), "the run ends");
}
