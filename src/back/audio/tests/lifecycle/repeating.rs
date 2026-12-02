// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{Arc, atomic::AtomicUsize};

use super::{
    super::{
        fakes::{Gate, cues, sounds},
        voice::{audio, fired_promising},
    },
    held_before, hung, on_a_and_b, opens, stayed_silent, until_playing,
};
use crate::{
    back::{Command, CueId, READY_AHEAD, workspace::tests::GO},
    waiting,
};

#[test]
fn a_second_go_of_the_cue_while_the_file_opens_plays_one_sound() {
    let (_directory, workspace) = fired_promising(audio(), 2.0, 2.0);
    let (gate, done) = (Gate::closed(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, mut mix) = hung(&gate, &done, &workspace);
    let workspace = audio.sync(workspace, READY_AHEAD);
    gate.holds(1);
    let again = workspace
        .apply(Command::Standby {
            list: 0,
            cue: Some(CueId(1)),
        })
        .apply(GO);
    let again = audio.sync(again, READY_AHEAD);
    assert_eq!(cues(&audio), [0_u32; 0]);
    gate.release();
    opens(&done, 2);
    let playing = until_playing(&mut audio, again, 1);
    let (_, _) = stayed_silent(&mut audio, playing);
    assert_eq!(sounds(&mut mix), 1, "one run, one sound");
}

#[test]
fn a_second_go_after_the_first_run_began_to_sound_replaces_its_sound() {
    let (_directory, workspace) = fired_promising(audio(), 2.0, 2.0);
    let (gate, done) = (Gate::default(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, mut mix) = hung(&gate, &done, &workspace);
    let workspace = until_playing(&mut audio, workspace, 1);
    assert_eq!(sounds(&mut mix), 1);
    gate.close();
    let again = workspace
        .apply(Command::Standby {
            list: 0,
            cue: Some(CueId(1)),
        })
        .apply(GO);
    let again = audio.sync(again, READY_AHEAD);
    assert_eq!(cues(&audio), [0_u32; 0], "the old sound ends at once");
    assert_eq!(sounds(&mut mix), 0);
    gate.holds(1);
    gate.release();
    until_playing(&mut audio, again, 1);
    assert_eq!(sounds(&mut mix), 1);
}

#[test]
fn pause_while_the_file_opens_starts_the_sound_held_until_resumed() {
    let (_directory, workspace) = fired_promising(audio(), 2.0, 2.0);
    let (gate, done) = (Gate::closed(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, mut mix) = hung(&gate, &done, &workspace);
    let workspace = audio.sync(workspace, READY_AHEAD);
    gate.holds(1);
    let workspace = audio.sync(workspace.apply(Command::Pause(true)), READY_AHEAD);
    gate.release();
    let workspace = until_playing(&mut audio, workspace, 1);
    assert!(
        held_before(&audio, &mut [&mut mix], 0.05),
        "the sound plays on though the run is paused"
    );
    let mut workspace = audio.sync(workspace.apply(Command::Pause(false)), READY_AHEAD);
    waiting::until("the sound playing on after the resume", || {
        mix.render(&mut [0.0_f32; 800]);
        workspace = audio.sync(std::mem::take(&mut workspace), READY_AHEAD);
        audio.voices[&CueId(1)]
            .position()
            .filter(|place| *place > 0.1)
    });
}

#[test]
fn pause_while_the_second_device_opens_joins_it_held_until_resumed() {
    let (gate, done) = (Gate::default(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = on_a_and_b(&gate, &done);
    gate.close();
    let workspace = (0..3).fold(workspace, |workspace, _| audio.sync(workspace, READY_AHEAD));
    gate.holds(1);
    let workspace = audio.sync(workspace.apply(Command::Pause(true)), READY_AHEAD);
    gate.release();
    let workspace = until_playing(&mut audio, workspace, 2);
    assert!(
        held_before(&audio, &mut [&mut mix_a, &mut mix_b], 0.05),
        "a sound plays on though the run is paused"
    );
    let mut workspace = audio.sync(workspace.apply(Command::Pause(false)), READY_AHEAD);
    let at = waiting::until("both sounds playing on after the resume", || {
        mix_a.render(&mut [0.0_f32; 800]);
        mix_b.render(&mut [0.0_f32; 800]);
        workspace = audio.sync(std::mem::take(&mut workspace), READY_AHEAD);
        Some(audio.voices[&CueId(1)].positions()).filter(|at| at.iter().all(|place| *place > 0.1))
    });
    assert!((at[0] - at[1]).abs() < 0.05, "{at:?}");
}
