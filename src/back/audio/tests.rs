// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod ahead;
mod channels;
mod containers;
mod cutting;
mod devamping;
mod device;
mod fakes;
mod faults;
mod leaving;
mod opener;
mod opening;
mod patch;
mod preloading;
mod retry;
mod routing;
mod starting;
mod voice;
mod wording;

use std::{
    fs,
    path::{Path, PathBuf},
};

use kira::{
    AudioManager, AudioManagerSettings,
    backend::mock::{MockBackend, MockBackendSettings},
};
use tempfile::TempDir;

use super::{
    Audio, READY_AHEAD,
    sound::preload::{Ask, Preloaded, Preloader, Wanted},
    upcoming,
};
use crate::{
    back::{Clip, CueId, Workspace},
    waiting,
};

/// Returns the manager of kira on its mock backend, which plays one buffer of
/// `frames` frames at `rate` frames a second each time a test lets it
fn mock_manager(rate: u32, frames: usize) -> AudioManager<MockBackend> {
    AudioManager::new(AudioManagerSettings {
        backend_settings: MockBackendSettings { sample_rate: rate },
        internal_buffer_size: frames,
        ..AudioManagerSettings::default()
    })
    .expect("the mock backend starts")
}

fn upcoming_cues(workspace: &Workspace) -> Vec<u32> {
    cues_within(workspace, READY_AHEAD)
}

fn cues_within(workspace: &Workspace, ahead: f64) -> Vec<u32> {
    upcoming(workspace, ahead)
        .into_iter()
        .map(|ask| ask.cue.0)
        .collect()
}

/// Returns the ask of cue 1 for `wanted`, at no change of level
fn ask(wanted: &Wanted) -> Ask {
    Ask {
        cue: CueId(1),
        wanted: wanted.clone(),
        level: 0.0,
    }
}

/// Returns `seconds` of silence as a mono WAV file at 8000 frames a second
pub(in crate::back) fn silence(seconds: f32) -> Vec<u8> {
    silence_at(seconds, 8000)
}

pub(in crate::back) fn silence_at(seconds: f32, rate: u32) -> Vec<u8> {
    silence_in(seconds, rate, 1)
}

/// Returns `seconds` of silence as a WAV file in 16 bits
fn silence_in(seconds: f32, rate: u32, channels: u16) -> Vec<u8> {
    let width = 2 * channels;
    let data = (seconds * rate as f32) as u32 * u32::from(width);
    [
        b"RIFF".as_slice(),
        &(36 + data).to_le_bytes(),
        b"WAVE",
        b"fmt ",
        &16_u32.to_le_bytes(),
        &1_u16.to_le_bytes(),
        &channels.to_le_bytes(),
        &rate.to_le_bytes(),
        &(rate * u32::from(width)).to_le_bytes(),
        &width.to_le_bytes(),
        &16_u16.to_le_bytes(),
        b"data",
        &data.to_le_bytes(),
        &vec![0; data as usize],
    ]
    .concat()
}

/// Returns the whole of a tenth of a second of sound in `path` as wanted
fn whole(path: &Path) -> Wanted {
    Wanted {
        path: path.to_owned(),
        clip: Clip {
            start: 0.0,
            end: 0.1,
            looping: None,
        },
    }
}

/// Returns a temporary directory that holds `name`, a file of `bytes`, with
/// the path of the file.  The directory goes when it drops, so that a test
/// holds it in a binding such as `_directory`, and never in `_`.
pub(in crate::back) fn saved(name: &str, bytes: &[u8]) -> (TempDir, PathBuf) {
    let directory = TempDir::new().expect("a temporary directory can be made");
    let path = directory.path().join(name);
    fs::write(&path, bytes).expect("the file can be written");
    (directory, path)
}

fn silent_file() -> (TempDir, Wanted) {
    let (directory, file) = saved("silence.wav", &silence(0.1));
    (directory, whole(&file))
}

/// Waits until `done` holds of `preloader`, taking in what its thread made,
/// and returns none once the limit of the tests has passed
fn collecting(preloader: &mut Preloader, done: impl Fn(&Preloader) -> bool) -> Option<()> {
    waiting::within(waiting::LIMIT, || {
        preloader.collect();
        done(preloader).then_some(())
    })
}

/// Returns what `preloader` made for `cue`, once its thread has made it, or
/// none once the limit of the tests has passed
fn made(
    preloader: &mut Preloader,
    cue: CueId,
    wanted: &Wanted,
) -> Option<Result<Preloaded, String>> {
    waiting::within(waiting::LIMIT, || {
        preloader.collect();
        preloader.take(cue, wanted)
    })
}

/// Waits until `done` holds, taking in the answers of the threads of the
/// devices as a sync does
fn until(audio: &mut Audio, done: impl Fn(&Audio) -> bool) {
    waiting::until("an answer of the threads of the devices", || {
        audio.arrived();
        done(audio).then_some(())
    });
}

/// Waits until the threads of the devices have answered every job
fn settle(audio: &mut Audio) {
    until(audio, |audio| !audio.opener.busy());
}
