// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sound of a device that joins a run late: where it lands, whether it
//! is paused and at what level, and what the files and threads that open it
//! leave behind

mod landing;
// Files that the process holds open, which Linux alone lists in /proc/self/fd
#[cfg(target_os = "linux")]
mod leftovers;

use super::{
    ask_on, collecting,
    counted::Files,
    fakes::{Fake, Gate, MAIN, SUB, named},
    going::wanted,
    routing::sent_to,
    saved, silence,
};
use crate::{
    back::{
        Audio, Command, Cue, CueId, Device, OutputEdit, READY_AHEAD, Workspace,
        audio::sound::{
            mixer::{Mix, Mixer},
            opener::Opener,
            preload::Preloader,
        },
        workspace::tests::GO,
    },
    testing::{fresh, loaded, sound},
};

/// Syncs `audio` three times with `workspace`, which lets a thread that has
/// been started get going, and returns the workspace
fn synced(audio: &mut Audio, workspace: Workspace) -> Workspace {
    (0..3).fold(workspace, |workspace, _| audio.sync(workspace, READY_AHEAD))
}

/// Renders `frames` frames of two channels from `mix`
fn render(mix: &mut Mix, frames: usize) {
    mix.render(&mut vec![0.0_f32; frames * 2]);
}

/// Renders `frames` frames from `mix` and returns the loudest sample
fn peak(mix: &mut Mix, frames: usize) -> f32 {
    let mut out = vec![0.0_f32; frames * 2];
    mix.render(&mut out);
    out.iter()
        .fold(0.0, |loudest, sample| sample.abs().max(loudest))
}

/// Returns `seconds` of a constant sound as a mono WAV file
fn loud(seconds: f32) -> Vec<u8> {
    let silent = silence(seconds);
    let (header, data) = silent.split_at(44);
    header
        .iter()
        .copied()
        .chain(data.chunks(2).flat_map(|_| 8192_i16.to_le_bytes()))
        .collect()
}

/// Returns audio on the devices `a` and `b`, as [`on_both`] has it, for the
/// show in which GO has fired `cue`, which plays the file of two seconds
/// in its files, and the mixes of the devices
fn two_devices(cue: Cue, bytes: &[u8]) -> (Audio, Workspace, Mix, Mix, Files) {
    let (directory, _) = saved("silence.wav", bytes);
    let files = Files::new(directory);
    let workspace = fresh(vec![cue])
        .directory(files.path())
        .apply(loaded(1, "silence.wav", sound(2.0)))
        .apply(GO)
        .apply(Command::EditOutput(MAIN, OutputEdit::Device(named("a"))))
        .apply(Command::add_output(1, 1))
        .apply(Command::EditOutput(SUB, OutputEdit::Device(named("b"))));
    let mut audio = Audio::open(&Device::Default);
    audio.opener = Opener::with(Fake::default());
    let (a, mix_a) = Mixer::bench(2, 2, 8000, 16);
    let (b, mix_b) = Mixer::bench(2, 2, 8000, 16);
    audio.mixers.insert(Some("a".to_owned()), Ok(a));
    audio.mixers.insert(Some("b".to_owned()), Ok(b));
    (audio, sent_to(workspace, &[MAIN, SUB]), mix_a, mix_b, files)
}

/// Makes the files of the sounds of `audio` open as the counting decoders of
/// `files`, once `gate` lets them, and makes the sound of cue 1 ready on the
/// device `a`
fn hung(audio: &mut Audio, workspace: &Workspace, gate: &Gate, files: &Files) {
    let (gate, open) = (gate.clone(), files.decoders.opener());
    audio.preloader = Preloader::with(move |wanted| {
        gate.pass();
        open(wanted)
    });
    audio.preloader.want(vec![ask_on(&wanted(workspace), "a")]);
    collecting(&mut audio.preloader, |preloader| preloader.ready(CueId(1)))
        .expect("the sound is made ready");
}
