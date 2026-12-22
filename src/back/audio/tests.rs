// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod ahead;
mod channels;
mod containers;
mod counted;
mod cutting;
mod devamping;
mod device;
mod edits;
mod fakes;
mod faults;
mod going;
mod joining;
mod late;
mod leaving;
mod lifecycle;
mod opener;
mod opening;
mod output_edits;
mod patch;
mod preloading;
mod retry;
mod retrying;
mod routing;
mod several;
mod starting;
mod together;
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
    upcoming::upcoming,
};
use crate::{
    back::{Clip, CueId, Workspace},
    testing::temporary,
    waiting,
};

impl Audio {
    /// Returns `workspace` once the sound has caught up with it, with the
    /// cues that may fire next worked out from it, as the interface has the
    /// sound catch up
    pub(super) fn sync(&mut self, workspace: Workspace, ahead: f64) -> Workspace {
        let failures = self.catch_up(&workspace, &workspace.ahead(), ahead);
        failures.into_iter().fold(workspace, Workspace::apply)
    }
}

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
    upcoming(workspace, &workspace.ahead(), ahead, |_| vec![None])
        .into_iter()
        .map(|ask| ask.cue.0)
        .collect()
}

/// Returns the ask of cue 1 for `wanted` on the default device, at no change
/// of level
fn ask(wanted: &Wanted) -> Ask {
    Ask {
        cue: CueId(1),
        device: None,
        wanted: wanted.clone(),
        level: 0.0,
    }
}

/// Returns the ask of cue 1 for `wanted` on the device `device`
fn ask_on(wanted: &Wanted, device: &str) -> Ask {
    Ask {
        device: Some(device.to_owned()),
        ..ask(wanted)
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
    Wanted::new(
        path.to_owned(),
        Clip {
            start: 0.0,
            end: 0.1,
            looping: None,
        },
    )
}

/// Returns a temporary directory that holds `name`, a file of `bytes`, with
/// the path of the file.  The directory goes when it drops, so that a test
/// holds it in a binding such as `_directory`, and never in `_`.
pub(in crate::back) fn saved(name: &str, bytes: &[u8]) -> (TempDir, PathBuf) {
    let directory = temporary();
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
        preloader.take(cue, &None, wanted)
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
