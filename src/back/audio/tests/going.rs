// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::{
    ask, collecting,
    fakes::{Fake, Gate, cues, patch, sounds},
    voice::{audio, fired_promising},
};
use crate::{
    back::{
        Audio, Command, CueId, Device, Problem, READY_AHEAD, TICK, Workspace,
        audio::sound::{
            mixer::{Mix, Mixer},
            opener::Opener,
            preload::{Opened, Preloader, Wanted, opened},
        },
    },
    waiting,
};

/// Returns audio with a mixer for the default device, which opens each sound
/// that runs may start with `make`, and the mix that plays it
fn opening(
    make: impl Fn(&Wanted) -> Result<Opened, String> + Send + Sync + 'static,
    workspace: &Workspace,
) -> (Audio, Mix) {
    let mut audio = Audio::open(&Device::Default);
    audio.opener = Opener::with(Fake::default());
    audio.preloader = Preloader::with(make);
    let (mixer, mix) = Mixer::bench(2, 2, 8000, 16);
    audio.mixers.insert(None, Ok(mixer));
    audio.patch = patch(workspace);
    (audio, mix)
}

/// Returns audio whose files open once `gate` lets them, as a drive that has
/// gone to sleep holds them until it wakes
fn gated(gate: &Gate, workspace: &Workspace) -> (Audio, Mix) {
    let gate = gate.clone();
    opening(
        move |wanted| {
            gate.pass();
            opened(wanted)
        },
        workspace,
    )
}

/// Returns what cue 1 of `workspace` wants as a sound
pub(super) fn wanted(workspace: &Workspace) -> Wanted {
    let cue = workspace.cue(CueId(1)).expect("the cue is there");
    Wanted::new(
        workspace.path(cue).expect("the cue has a file"),
        workspace
            .active_of(CueId(1))
            .and_then(|active| active.sound())
            .expect("the cue has sound"),
    )
}

#[test]
fn sound_that_is_not_ready_starts_once_its_file_opens_and_not_before() {
    let (_directory, workspace) = fired_promising(audio(), 0.5, 0.5);
    let gate = Gate::closed();
    let (mut audio, mut mix) = gated(&gate, &workspace);
    audio.sync(workspace.clone(), READY_AHEAD);
    assert_eq!(cues(&audio), [0_u32; 0], "the file is still opening");
    assert_eq!(audio.checks(), Some(TICK), "the interface looks again soon");
    gate.release();
    waiting::until("the sound starting", || {
        audio.sync(workspace.clone(), READY_AHEAD);
        (cues(&audio) == [1]).then_some(())
    });
    assert_eq!(sounds(&mut mix), 1);
    assert_eq!(audio.checks(), None, "nothing is waited for now");
}

#[test]
fn sound_made_ready_ahead_starts_in_the_sync_of_its_go() {
    let (_directory, workspace) = fired_promising(audio(), 0.5, 0.5);
    let (mut audio, mut mix) = gated(&Gate::default(), &workspace);
    audio.preloader.want(vec![ask(&wanted(&workspace))]);
    collecting(&mut audio.preloader, |preloader| preloader.ready(CueId(1)))
        .expect("the sound is made ready");
    audio.sync(workspace, READY_AHEAD);
    assert_eq!(cues(&audio), [1]);
    assert_eq!(sounds(&mut mix), 1);
    assert!(
        !audio.preloader.hurrying(),
        "no file was opened for the run"
    );
}

#[test]
fn sound_that_failed_to_be_made_ready_is_opened_again_on_a_thread_of_its_own() {
    let (_directory, workspace) = fired_promising(audio(), 0.5, 0.5);
    let opens = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&opens);
    let (mut audio, _) = opening(
        move |wanted| match counted.fetch_add(1, Ordering::SeqCst) {
            0 => Err("the drive has not answered".to_owned()),
            _ => opened(wanted),
        },
        &workspace,
    );
    audio.preloader.want(vec![ask(&wanted(&workspace))]);
    collecting(&mut audio.preloader, |preloader| preloader.failed(CueId(1)))
        .expect("the sound fails to be made ready");
    audio.sync(workspace.clone(), READY_AHEAD);
    assert_eq!(cues(&audio), [0_u32; 0], "the second open is under way");
    waiting::until("the sound starting", || {
        audio.sync(workspace.clone(), READY_AHEAD);
        (cues(&audio) == [1]).then_some(())
    });
    assert_eq!(opens.load(Ordering::SeqCst), 2);
}

#[test]
fn sound_whose_file_fails_to_open_marks_its_cue_as_one_that_cannot_play() {
    let (_directory, workspace) = fired_promising(audio(), 0.5, 0.5);
    let (mut audio, _) = opening(|_| Err("the file is gone".to_owned()), &workspace);
    let synced = waiting::until("the failure", || {
        let synced = audio.sync(workspace.clone(), READY_AHEAD);
        synced
            .cue(CueId(1))
            .and_then(|cue| synced.problem(cue))
            .is_some()
            .then_some(synced)
    });
    let cue = synced.cue(CueId(1)).expect("the cue is there");
    assert!(matches!(
        synced.problem(cue),
        Some(Problem::LoadFailed(reason)) if reason == "the file is gone"
    ));
    assert_eq!(cues(&audio), [0_u32; 0]);
}

#[test]
fn run_that_ends_while_its_file_opens_is_not_waited_for() {
    let (_directory, workspace) = fired_promising(audio(), 0.5, 0.5);
    let gate = Gate::closed();
    let (mut audio, _) = gated(&gate, &workspace);
    audio.sync(workspace.clone(), READY_AHEAD);
    assert!(audio.preloader.hurrying());
    audio.sync(workspace.apply(Command::Stop(CueId(1))), READY_AHEAD);
    assert!(!audio.preloader.hurrying());
    assert_eq!(audio.checks(), None);
    gate.release();
}
