// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    super::{fakes::Gate, joining::gated, silence, voice::audio},
    hung, loud, peak, render, synced, two_devices,
};
use crate::{
    back::{Command, Cue, CueId, Edit, READY_AHEAD},
    waiting,
};

#[test]
fn a_device_that_joins_a_paused_run_stays_where_the_others_are_paused() {
    let gate = Gate::default();
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = gated(&gate);
    gate.close();
    let workspace = synced(&mut audio, workspace);
    gate.holds(1);
    render(&mut mix_a, 400);
    let workspace = synced(&mut audio, workspace.apply(Command::Pause(true)));
    render(&mut mix_a, 400);
    let before = audio.voices[&CueId(1)].positions();
    gate.release();
    waiting::until("the sound joining", || {
        audio.sync(workspace.clone(), READY_AHEAD);
        (audio.voices[&CueId(1)].keys().len() == 2).then_some(())
    });
    render(&mut mix_a, 800);
    render(&mut mix_b, 800);
    let at = audio.voices[&CueId(1)].positions();
    assert!(
        (at[1] - at[0]).abs() < 0.005,
        "the paused sound that joined sits where the others do: {before:?} then {at:?}"
    );
    assert!(
        (at[0] - before[0]).abs() < 1e-6,
        "the others stay paused: {before:?} then {at:?}"
    );
}

#[test]
fn a_device_that_joins_after_a_pass_of_the_loop_lands_in_step() {
    let cue = Cue {
        looping: true,
        loop_start: 0.1_f32.into(),
        loop_end: 0.3_f32.into(),
        ..audio()
    };
    let gate = Gate::default();
    let (mut audio, workspace, mut mix_a, _mix_b, _directory) = two_devices(cue, &silence(2.0));
    hung(&mut audio, &workspace, &gate);
    gate.close();
    let workspace = synced(&mut audio, workspace);
    gate.holds(1);
    assert_eq!(audio.voices[&CueId(1)].keys().len(), 1);
    // The run plays on through several passes of its loop
    let mut workspace = workspace;
    waiting::until("the run passing the loop", || {
        render(&mut mix_a, 80);
        workspace = audio.sync(
            std::mem::take(&mut workspace).apply(Command::Tick(0.01)),
            READY_AHEAD,
        );
        workspace
            .active_of(CueId(1))
            .is_some_and(|active| active.played() > 0.7)
            .then_some(())
    });
    gate.release();
    waiting::until("the sound joining", || {
        audio.sync(workspace.clone(), READY_AHEAD);
        (audio.voices[&CueId(1)].keys().len() == 2).then_some(())
    });
    let at = audio.voices[&CueId(1)].positions();
    assert!(
        (at[1] - at[0]).abs() < 0.05 && at.iter().all(|place| (0.09..=0.32).contains(place)),
        "both sit in the loop at one place: {at:?}"
    );
}

#[test]
fn a_device_that_joins_after_a_change_of_level_plays_at_the_new_level() {
    let gate = Gate::default();
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = two_devices(audio(), &loud(2.0));
    hung(&mut audio, &workspace, &gate);
    gate.close();
    let workspace = synced(&mut audio, workspace);
    gate.holds(1);
    let workspace = synced(
        &mut audio,
        workspace.apply(Command::Edit(CueId(1), Edit::Level(-12.0))),
    );
    // The level has glided by now
    render(&mut mix_a, 2000);
    gate.release();
    waiting::until("the sound joining", || {
        audio.sync(workspace.clone(), READY_AHEAD);
        (audio.voices[&CueId(1)].keys().len() == 2).then_some(())
    });
    // A decoder that runs behind the mix leaves a moment of silence
    let (first, second) = waiting::until("both sounds heard", || {
        let (first, second) = (peak(&mut mix_a, 80), peak(&mut mix_b, 80));
        (first > 0.0 && second > 0.0).then_some((first, second))
    });
    assert!(
        (second / first - 1.0).abs() < 0.1,
        "the first plays at {first} and the joined sound at {second}"
    );
}
