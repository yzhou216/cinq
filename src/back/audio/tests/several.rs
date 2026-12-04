// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cues on two or three devices, as devices fail, come back, and change

use super::{
    counted::Files,
    fakes::{MAIN, SUB, named, sounds},
    routing::{after_a_frame, on_both, readied, sent_to, started},
    settle,
};
use crate::{
    back::{
        Audio, Command, CueId, Fault, OutputEdit, OutputId, READY_AHEAD, Workspace,
        audio::sound::{
            mixer::{Mix, Mixer},
            preload::Preloader,
        },
        workspace::tests::GO,
    },
    waiting,
};

const THIRD: OutputId = OutputId(3);

/// Returns what [`on_both`] does, with a third output on the device `c`,
/// which has its mixer open too, and the cue sending to all three
fn on_three() -> (Audio, Workspace, [Mix; 3], Files) {
    let (mut audio, workspace, mix_a, mix_b, files) = on_both();
    let workspace = workspace
        .apply(Command::add_output(2, 1))
        .apply(Command::EditOutput(THIRD, OutputEdit::Device(named("c"))));
    let (c, mix_c) = Mixer::bench(2, 2, 8000, 16);
    audio.mixers.insert(Some("c".to_owned()), Ok(c));
    (
        audio,
        sent_to(workspace, &[MAIN, SUB, THIRD]),
        [mix_a, mix_b, mix_c],
        files,
    )
}

/// Returns whether `positions` are `count` places within `apart` of each
/// other
fn together(positions: &[f64], count: usize, apart: f64) -> bool {
    positions.len() == count
        && positions
            .windows(2)
            .all(|two| (two[0] - two[1]).abs() < apart)
}

/// Renders `mixes` until the first sound of the run has played past
/// `seconds`, as devices do.  Threads open the files of the devices in any
/// order, so the first sound may be on any of them.
fn rendered_past(audio: &Audio, mixes: &mut [&mut Mix], seconds: f64) -> f64 {
    waiting::until("the sound playing on", || {
        mixes
            .iter_mut()
            .for_each(|mix| mix.render(&mut [0.0_f32; 800]));
        audio.voices[&CueId(1)]
            .positions()
            .first()
            .copied()
            .filter(|place| *place > seconds)
    })
}

#[test]
fn a_cue_made_ready_on_three_devices_starts_all_in_the_first_sync_at_one_position() {
    let (mut audio, workspace, _mixes, _files) = on_three();
    let workspace = started(&mut audio, workspace, 3);
    let workspace = readied(&mut audio, workspace);
    audio.sync(workspace.apply(GO), READY_AHEAD);
    let at = audio.voices[&CueId(1)].positions();
    assert!(
        together(&at, 3, 1e-6) && at[0] < 0.05,
        "all three start at the start of the clip: {at:?}"
    );
    assert!(
        !audio.preloader.hurrying(),
        "no file was opened for the run"
    );
}

#[test]
fn a_device_that_comes_back_joins_where_the_run_is_and_starts_with_the_next_go() {
    let (mut audio, workspace, mut mix_a, _mix_b, files) = on_both();
    audio.preloader = Preloader::with(files.decoders.opener());
    let missing = Fault::Missing("there is no audio device".to_owned());
    audio.mixers.insert(Some("b".to_owned()), Err(missing));
    let workspace = started(&mut audio, workspace, 1);
    files.decoders.filled();
    let led = rendered_past(&audio, &mut [&mut mix_a], 0.3);
    // The device that is not there is tried again on its thread, whose answer
    // would take the place of the mixer that comes back
    settle(&mut audio);
    let (back, mut mix_b) = Mixer::bench(2, 2, 8000, 16);
    audio.mixers.insert(Some("b".to_owned()), Ok(back));
    let workspace = started(&mut audio, workspace, 2);
    let at = audio.voices[&CueId(1)].positions();
    assert!(together(&at, 2, 0.05) && at[1] >= led, "{at:?} after {led}");
    assert_eq!(after_a_frame(&mut mix_b), 1);
    // The next GO finds a sound made ready on the device that came back
    let workspace = readied(&mut audio, workspace);
    audio.sync(workspace.apply(GO), READY_AHEAD);
    let at = audio.voices[&CueId(1)].positions();
    assert!(
        together(&at, 2, 1e-6) && at[0] < 0.05,
        "both start together: {at:?}"
    );
    assert!(!audio.preloader.hurrying());
}

#[test]
fn an_output_moved_to_another_device_joins_there_and_the_next_go_starts_both_together() {
    let (mut audio, workspace, [mut mix_a, mut mix_b, mut mix_c], files) = on_three();
    audio.preloader = Preloader::with(files.decoders.opener());
    let workspace = started(&mut audio, sent_to(workspace, &[MAIN, SUB]), 2);
    files.decoders.filled();
    let led = rendered_past(&audio, &mut [&mut mix_a, &mut mix_b], 0.3);
    let moved = workspace.apply(Command::EditOutput(SUB, OutputEdit::Device(named("c"))));
    waiting::until("the sound joining on the new device", || {
        audio.sync(moved.clone(), READY_AHEAD);
        let voice = &audio.voices[&CueId(1)];
        (voice.keys().len() == 2 && voice.keys().contains(&&Some("c".to_owned()))).then_some(())
    });
    let at = audio.voices[&CueId(1)].positions();
    assert!(together(&at, 2, 0.05) && at[1] >= led, "{at:?} after {led}");
    assert_eq!(sounds(&mut mix_b), 0, "the old device is silent");
    assert_eq!(after_a_frame(&mut mix_c), 1);
    assert_eq!(after_a_frame(&mut mix_a), 1);
    let ready = readied(&mut audio, moved);
    audio.sync(ready.apply(GO), READY_AHEAD);
    let at = audio.voices[&CueId(1)].positions();
    assert!(
        together(&at, 2, 1e-6) && at[0] < 0.05,
        "both start together: {at:?}"
    );
    assert!(!audio.preloader.hurrying());
}
