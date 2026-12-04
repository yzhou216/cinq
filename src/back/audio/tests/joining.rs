// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The second and later devices of a cue, which join the run once threads
//! have opened their files

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use super::{
    ask_on, collecting,
    counted::Files,
    fakes::{Gate, MAIN, SUB, sounds},
    going::wanted,
    routing::{after_a_frame, on_both, readied, sent_to, started},
};
use crate::{
    back::{
        Audio, Command, CueId, Problem, READY_AHEAD, TICK, Workspace,
        audio::sound::{mixer::Mix, preload::Preloader},
        workspace::tests::GO,
    },
    waiting,
};

#[test]
fn a_sound_that_starts_on_a_device_plays_on_from_where_the_run_is_and_keeps_the_sound_for_its_next_go()
 {
    let (mut audio, workspace, mut mix_a, _mix_b, files) = on_both();
    audio.preloader = Preloader::with(files.decoders.opener());
    let workspace = started(&mut audio, workspace, 2);
    // Standby is back on the cue
    let workspace = readied(&mut audio, workspace);
    // A send to one device only ends the sound on the other, and a send
    // to both again starts it on the other alone
    let workspace = audio.sync(sent_to(workspace, &[MAIN]), READY_AHEAD);
    files.decoders.filled();
    // The sound that stays plays on, as a device takes it
    let led = waiting::until("the sound playing on", || {
        mix_a.render(&mut [0.0_f32; 800]);
        audio.voices[&CueId(1)]
            .position()
            .filter(|place| *place > 0.2)
    });
    let both = sent_to(workspace, &[MAIN, SUB]);
    waiting::until("the sound joining", || {
        audio.sync(both.clone(), READY_AHEAD);
        (audio.voices[&CueId(1)].keys().len() == 2).then_some(())
    });
    let at = audio.voices[&CueId(1)].positions();
    assert!(
        at.len() == 2 && (at[1] - led).abs() < 0.05 && (at[0] - led).abs() < 0.05,
        "{at:?} after {led}"
    );
    // The sound of the device that played on is the one made ready, and
    // that of the device that joined is made ready in its turn
    assert!(audio.preloader.ready_on(CueId(1), &Some("a".to_owned())));
    waiting::until("the sound being made ready on both devices", || {
        audio.sync(both.clone(), READY_AHEAD);
        audio.preloader.ready(CueId(1)).then_some(())
    });
}

#[test]
fn a_send_that_returns_starts_the_sound_on_its_device_alone() {
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = on_both();
    let workspace = started(&mut audio, workspace, 2);
    let workspace = audio.sync(sent_to(workspace, &[MAIN]), READY_AHEAD);
    assert_eq!((sounds(&mut mix_a), sounds(&mut mix_b)), (1, 0));
    started(&mut audio, sent_to(workspace, &[MAIN, SUB]), 2);
    assert_eq!(
        (after_a_frame(&mut mix_a), after_a_frame(&mut mix_b)),
        (1, 1)
    );
}

#[test]
fn a_run_that_the_clock_started_long_before_its_first_tick_starts_every_device_together() {
    let (mut audio, workspace, _mix_a, _mix_b, _directory) = on_both();
    let workspace = started(&mut audio, workspace, 2);
    let workspace = readied(&mut audio, workspace);
    // GO fires the cue again, and a long frame passes before the next sync
    let workspace = audio.sync(workspace.apply(GO).apply(Command::Tick(0.5)), READY_AHEAD);
    assert!(
        workspace
            .active_of(CueId(1))
            .expect("the cue runs")
            .played()
            > 0.4
    );
    // The first device starts at the start of the clip with the sound made
    // ready, and the second joins where the first is, not where the clock
    // says, so that they play together
    started(&mut audio, workspace, 2);
    let at = audio.voices[&CueId(1)].positions();
    assert!(at.iter().all(|place| *place < 0.1), "{at:?}");
}

/// Returns what [`on_both`] does, with files that open once `gate` lets them,
/// as a drive that has gone to sleep holds them until it wakes, and the sound
/// of cue 1 made ready, so that GO starts it on the first device at once
pub(super) fn gated(gate: &Gate) -> (Audio, Workspace, Mix, Mix, Files) {
    let (mut audio, workspace, mix_a, mix_b, files) = on_both();
    let (gate, open) = (gate.clone(), files.decoders.opener());
    audio.preloader = Preloader::with(move |wanted| {
        gate.pass();
        open(wanted)
    });
    audio.preloader.want(vec![ask_on(&wanted(&workspace), "a")]);
    collecting(&mut audio.preloader, |preloader| preloader.ready(CueId(1)))
        .expect("the sound is made ready");
    (audio, workspace, mix_a, mix_b, files)
}

#[test]
fn a_second_device_whose_file_hangs_waits_while_the_first_plays_and_joins_once_it_opens() {
    let gate = Gate::default();
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = gated(&gate);
    gate.close();
    // GO starts the first device, and the file of the second hangs
    let workspace = (0..3).fold(workspace, |workspace, _| audio.sync(workspace, READY_AHEAD));
    assert_eq!(audio.voices[&CueId(1)].keys().len(), 1);
    assert_eq!((sounds(&mut mix_a), sounds(&mut mix_b)), (1, 0));
    assert_eq!(audio.checks(), Some(TICK), "the interface looks again soon");
    gate.release();
    started(&mut audio, workspace, 2);
    assert_eq!(
        (after_a_frame(&mut mix_a), after_a_frame(&mut mix_b)),
        (1, 1)
    );
    assert_eq!(audio.checks(), None, "nothing is waited for now");
}

#[test]
fn a_send_that_returns_while_its_file_hangs_leaves_the_sound_on_the_other_device_playing() {
    let gate = Gate::default();
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = gated(&gate);
    let workspace = started(&mut audio, workspace, 2);
    let workspace = audio.sync(sent_to(workspace, &[MAIN]), READY_AHEAD);
    assert_eq!((sounds(&mut mix_a), sounds(&mut mix_b)), (1, 0));
    // The send returns and the file hangs, as it can when the drive sleeps
    gate.close();
    let both = sent_to(workspace, &[MAIN, SUB]);
    let both = (0..3).fold(both, |workspace, _| audio.sync(workspace, READY_AHEAD));
    assert_eq!(audio.voices[&CueId(1)].keys().len(), 1);
    assert_eq!((sounds(&mut mix_a), sounds(&mut mix_b)), (1, 0));
    gate.release();
    started(&mut audio, both, 2);
    assert_eq!(
        (after_a_frame(&mut mix_a), after_a_frame(&mut mix_b)),
        (1, 1)
    );
}

#[test]
fn a_second_device_whose_file_fails_to_open_marks_the_cue_as_one_that_cannot_play() {
    let (mut audio, workspace, mut mix_a, _mix_b, files) = on_both();
    let open = files.decoders.opener();
    let gone = Arc::new(AtomicBool::new(false));
    let missing = Arc::clone(&gone);
    audio.preloader = Preloader::with(move |wanted| {
        if missing.load(Ordering::SeqCst) {
            Err("the file is gone".to_owned())
        } else {
            open(wanted)
        }
    });
    audio.preloader.want(vec![ask_on(&wanted(&workspace), "a")]);
    collecting(&mut audio.preloader, |preloader| preloader.ready(CueId(1)))
        .expect("the sound is made ready");
    gone.store(true, Ordering::SeqCst);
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
    assert!(audio.voices.is_empty());
    assert_eq!(sounds(&mut mix_a), 0, "the sound on the first device ends");
}
