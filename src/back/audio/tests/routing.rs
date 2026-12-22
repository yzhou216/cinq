// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    counted::Files,
    fakes::{Fake, Gate, MAIN, SUB, named, sounds},
    voice::{audio, fired_promising},
};
use crate::{
    back::{
        Audio, Channels, Command, CueId, Device, Edit, OutputEdit, OutputId, READY_AHEAD, Sends,
        Workspace,
        audio::sound::{
            mixer::{Mix, Mixer},
            opener::Opener,
        },
        workspace::tests::GO,
    },
    waiting,
};

/// Returns audio with the devices a and b open, the mixes of their mixers,
/// and the show in which the sound of one cue plays on both, from Main on a
/// and Sub on b, with the files of the show
pub(super) fn on_both() -> (Audio, Workspace, Mix, Mix, Files) {
    on_both_with(Fake::default())
}

/// Returns what [`on_both`] does, with devices that open as `fake` does
pub(super) fn on_both_with(fake: Fake) -> (Audio, Workspace, Mix, Mix, Files) {
    let (directory, workspace) = fired_promising(audio(), 2.0, 2.0);
    let files = Files::new(directory);
    let workspace = workspace
        .apply(Command::EditOutput(MAIN, OutputEdit::Device(named("a"))))
        .apply(Command::add_output(1, 1))
        .apply(Command::EditOutput(SUB, OutputEdit::Device(named("b"))));
    let workspace = sent_to(workspace, &[MAIN, SUB]);
    let mut audio = Audio::open(&Device::Default);
    audio.opener = Opener::with(fake);
    let (a, mix_a) = Mixer::bench(2, 2, 8000, 16);
    let (b, mix_b) = Mixer::bench(2, 2, 8000, 16);
    audio.mixers.insert(Some("a".to_owned()), Ok(a));
    audio.mixers.insert(Some("b".to_owned()), Ok(b));
    (audio, workspace, mix_a, mix_b, files)
}

/// Returns `workspace` with the sends of cue 1 changed to `outputs`, each at
/// no change of level
pub(super) fn sent_to(workspace: Workspace, outputs: &[OutputId]) -> Workspace {
    let sends: Sends = outputs.iter().map(|&output| (output, 0.0)).collect();
    workspace.apply(Command::Edit(CueId(1), Edit::Sends(Some(sends))))
}

/// Returns how many sounds `mix` holds after one frame, in which a sound
/// that was cut and begun again would still have its old sound fading out
/// beside it, for ten milliseconds
pub(super) fn after_a_frame(mix: &mut Mix) -> usize {
    mix.render(&mut [0.0_f32; 2]);
    mix.sounds()
}

/// Syncs `audio` with `workspace`, which standby puts back on cue 1, until
/// the sound for the next GO of the cue is made ready, and returns the
/// workspace
pub(super) fn readied(audio: &mut Audio, workspace: Workspace) -> Workspace {
    let mut workspace = workspace.apply(Command::Standby {
        list: 0,
        cue: Some(CueId(1)),
    });
    waiting::until("the sound being made ready", || {
        workspace = audio.sync(std::mem::take(&mut workspace), READY_AHEAD);
        audio.preloader.ready(CueId(1)).then_some(())
    });
    workspace
}

/// Syncs `audio` with `workspace` until the sound of cue 1 plays on `devices`
/// devices, which threads that open its files make it do after GO, and
/// returns the workspace
pub(super) fn started(audio: &mut Audio, workspace: Workspace, devices: usize) -> Workspace {
    let mut workspace = workspace;
    waiting::until("the sound starting", || {
        workspace = audio.sync(std::mem::take(&mut workspace), READY_AHEAD);
        audio
            .voices
            .get(&CueId(1))
            .is_some_and(|voice| voice.keys().len() == devices)
            .then_some(())
    });
    workspace
}

/// Main moving to channels that its device was not opened for, so that the
/// device opens again
fn wider() -> Command {
    Command::EditOutput(MAIN, OutputEdit::Channels(Channels::Stereo(11, 12)))
}

#[test]
fn moving_an_output_leaves_the_sound_on_two_devices_playing() {
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = on_both();
    let workspace = started(&mut audio, workspace, 2);
    assert_eq!((sounds(&mut mix_a), sounds(&mut mix_b)), (1, 1));
    let moved = Command::MoveOutput {
        output: SUB,
        by: -1,
    };
    audio.sync(workspace.apply(moved), READY_AHEAD);
    assert_eq!(
        (after_a_frame(&mut mix_a), after_a_frame(&mut mix_b)),
        (1, 1)
    );
}

#[test]
fn choosing_another_default_device_leaves_the_sounds_on_named_devices_playing() {
    let (mut audio, workspace, _mix_a, mut mix_b, _directory) = on_both();
    audio.default = Device::by_id("a");
    let on_default = workspace.apply(Command::EditOutput(
        MAIN,
        OutputEdit::Device(Device::Default),
    ));
    let workspace = started(&mut audio, on_default, 2);
    assert_eq!(sounds(&mut mix_b), 1);
    audio.route(&Device::by_id("c"));
    audio.sync(workspace, READY_AHEAD);
    assert!(matches!(
        audio.mixers.get(&Some("b".to_owned())),
        Some(Ok(_))
    ));
    assert_eq!(after_a_frame(&mut mix_b), 1);
    assert!(!audio.mixers.contains_key(&Some("a".to_owned())));
}

#[test]
fn a_device_that_reopens_leaves_the_sound_on_the_other_playing() {
    let (mut audio, workspace, _mix_a, mut mix_b, _directory) = on_both();
    let workspace = started(&mut audio, workspace, 2);
    audio.sync(workspace.apply(wider()), READY_AHEAD);
    assert_eq!(after_a_frame(&mut mix_b), 1);
}

#[test]
fn a_run_whose_only_device_reopens_keeps_the_sound_made_ready_for_its_next_go() {
    let gate = Gate::default();
    let fake = Fake {
        gate: gate.clone(),
        ..Fake::default()
    };
    let (mut audio, workspace, _mix_a, _mix_b, _directory) = on_both_with(fake);
    let workspace = started(&mut audio, sent_to(workspace, &[MAIN]), 1).apply(Command::Tick(1.0));
    let workspace = readied(&mut audio, workspace);
    // The device opens again, which ends the only sound of the run, and the
    // sound that starts in its place opens the file where the run is.  The
    // open hangs, since one that failed at once could answer within the sync
    // and let go of the sound of a device that has failed.
    gate.close();
    audio.sync(workspace.apply(wider()), READY_AHEAD);
    gate.holds(1);
    let kept = audio.preloader.ready(CueId(1));
    gate.release();
    assert!(kept);
}

#[test]
fn a_run_that_starts_with_no_device_open_keeps_the_sound_made_ready() {
    let gate = Gate::default();
    let fake = Fake {
        gate: gate.clone(),
        ..Fake::default()
    };
    let (mut audio, workspace, _mix_a, _mix_b, _directory) = on_both_with(fake);
    let workspace = started(&mut audio, workspace, 2);
    let workspace = readied(&mut audio, workspace);
    // No device is open when GO fires the cue, so no sound starts yet, and
    // the sound made ready waits for the device that comes to play it.  The
    // opens hang, so that none has answered.
    gate.close();
    audio.mixers.clear();
    audio.sync(workspace.apply(GO), READY_AHEAD);
    gate.holds(2);
    let kept = audio.preloader.ready(CueId(1));
    gate.release();
    assert!(kept);
}
