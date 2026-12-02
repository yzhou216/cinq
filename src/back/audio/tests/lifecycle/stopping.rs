// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    sync::{Arc, atomic::AtomicUsize},
    time::{Duration, Instant},
};

use super::{
    super::{
        fakes::{Gate, sounds},
        voice::{audio, fired_promising},
    },
    QUIET, hung, on_a_and_b, opens, stayed_silent,
};
use crate::{
    back::{Command, CueId, READY_AHEAD},
    waiting,
};

#[test]
fn stop_while_the_file_opens_starts_no_sound_once_it_has_opened() {
    let (_directory, workspace) = fired_promising(audio(), 0.5, 0.5);
    let (gate, done) = (Gate::closed(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, mut mix) = hung(&gate, &done, &workspace);
    let workspace = audio.sync(workspace, READY_AHEAD);
    gate.holds(1);
    let stopped = audio.sync(workspace.apply(Command::Stop(CueId(1))), READY_AHEAD);
    gate.release();
    opens(&done, 1);
    let (silent, _) = stayed_silent(&mut audio, stopped);
    assert!(silent, "the voice appeared after the stop");
    assert_eq!(sounds(&mut mix), 0);
}

#[test]
fn stop_while_the_second_device_opens_ends_the_first_and_never_joins_the_second() {
    let (gate, done) = (Gate::default(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = on_a_and_b(&gate, &done);
    gate.close();
    let workspace = (0..3).fold(workspace, |workspace, _| audio.sync(workspace, READY_AHEAD));
    gate.holds(1);
    assert_eq!((sounds(&mut mix_a), sounds(&mut mix_b)), (1, 0));
    let stopped = audio.sync(workspace.apply(Command::Stop(CueId(1))), READY_AHEAD);
    gate.release();
    opens(&done, 1);
    let (silent, _) = stayed_silent(&mut audio, stopped);
    assert!(silent);
    assert_eq!((sounds(&mut mix_a), sounds(&mut mix_b)), (0, 0));
}

#[test]
fn panic_while_the_file_opens_starts_no_sound() {
    let (_directory, workspace) = fired_promising(audio(), 2.0, 2.0);
    let (gate, done) = (Gate::closed(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, mut mix) = hung(&gate, &done, &workspace);
    let began = Instant::now();
    let workspace = audio.sync(workspace, READY_AHEAD);
    let first = began.elapsed();
    gate.holds(1);
    let panicked = workspace.apply(Command::Panic).apply(Command::Tick(0.25));
    let began = Instant::now();
    let panicked = audio.sync(panicked, READY_AHEAD);
    assert!(
        first + began.elapsed() < Duration::from_secs(2),
        "a sync waited"
    );
    gate.release();
    opens(&done, 1);
    let (silent, _) = stayed_silent(&mut audio, panicked);
    assert!(silent, "the sound started after the panic");
    assert_eq!(sounds(&mut mix), 0);
}

#[test]
fn panic_while_the_second_device_opens_does_not_start_it() {
    let (gate, done) = (Gate::default(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, workspace, _mix_a, mut mix_b, _directory) = on_a_and_b(&gate, &done);
    gate.close();
    let workspace = (0..3).fold(workspace, |workspace, _| audio.sync(workspace, READY_AHEAD));
    gate.holds(1);
    let panicked = workspace.apply(Command::Panic).apply(Command::Tick(0.25));
    let panicked = audio.sync(panicked, READY_AHEAD);
    gate.release();
    opens(&done, 1);
    let mut workspace = panicked;
    let joined = !waiting::quiet_for(QUIET, || {
        workspace = audio.sync(std::mem::take(&mut workspace), READY_AHEAD);
        audio.voices[&CueId(1)].keys().len() == 2
    });
    assert!(!joined, "the second device started after the panic");
    assert_eq!(sounds(&mut mix_b), 0);
}

#[test]
fn panic_that_finishes_before_the_file_opens_starts_no_sound() {
    let (_directory, workspace) = fired_promising(audio(), 2.0, 2.0);
    let (gate, done) = (Gate::closed(), Arc::new(AtomicUsize::new(0)));
    let (mut audio, mut mix) = hung(&gate, &done, &workspace);
    let workspace = audio.sync(workspace, READY_AHEAD);
    gate.holds(1);
    let faded = workspace.apply(Command::Panic).apply(Command::Tick(1.5));
    let faded = audio.sync(faded, READY_AHEAD);
    assert!(faded.active_of(CueId(1)).is_none(), "the panic is over");
    gate.release();
    opens(&done, 1);
    let (silent, _) = stayed_silent(&mut audio, faded);
    assert!(silent);
    assert_eq!(sounds(&mut mix), 0);
}
