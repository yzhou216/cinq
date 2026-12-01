// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What happens to a run while its file is still opening on a thread: a stop,
//! a panic, a pause, a second GO, a devamp, the show going, and a file that
//! opens late

mod ending;
mod repeating;
mod stopping;

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use tempfile::TempDir;

use super::{
    ask_on, collecting,
    fakes::{Fake, Gate, patch},
    going::wanted,
    routing::on_both,
};
use crate::{
    back::{
        Audio, CueId, READY_AHEAD, Workspace,
        audio::sound::{
            mixer::{Mix, Mixer},
            opener::Opener,
            preload::{Opened, Preloader, Wanted, opened},
        },
    },
    waiting,
};

/// How long a test watches for a sound that must not start, which is far
/// longer than the threads need to open a file of a tenth of a second
const QUIET: Duration = Duration::from_millis(200);

/// Returns audio with a mixer for the default device, which opens each file
/// with `make`, and the mix that plays it
fn with(
    make: impl Fn(&Wanted) -> Result<Opened, String> + Send + Sync + 'static,
    workspace: &Workspace,
) -> (Audio, Mix) {
    let mut audio = Audio::open(None);
    audio.opener = Opener::with(Fake::default());
    audio.preloader = Preloader::with(make);
    let (mixer, mix) = Mixer::bench(2, 2, 8000, 16);
    audio.mixers.insert(None, Ok(mixer));
    audio.patch = patch(workspace);
    (audio, mix)
}

/// Returns the opening of files that waits for `gate` as a drive that has
/// gone to sleep does, and counts each open that ends in `done`
fn gated_make(
    gate: &Gate,
    done: &Arc<AtomicUsize>,
) -> impl Fn(&Wanted) -> Result<Opened, String> + Send + Sync + 'static {
    let (gate, done) = (gate.clone(), Arc::clone(done));
    move |wanted| {
        gate.pass();
        let made = opened(wanted);
        done.fetch_add(1, Ordering::SeqCst);
        made
    }
}

/// Returns audio on the default device whose files open once `gate` lets
/// them
fn hung(gate: &Gate, done: &Arc<AtomicUsize>, workspace: &Workspace) -> (Audio, Mix) {
    with(gated_make(gate, done), workspace)
}

/// Returns what [`on_both`] does, with files that open once `gate` lets
/// them, and the sound of cue 1 made ready on the first device only, so that
/// GO starts the first device at once and the second waits for its file
fn on_a_and_b(gate: &Gate, done: &Arc<AtomicUsize>) -> (Audio, Workspace, Mix, Mix, TempDir) {
    let (mut audio, workspace, mix_a, mix_b, directory) = on_both();
    audio.preloader = Preloader::with(gated_make(gate, done));
    audio.preloader.want(vec![ask_on(&wanted(&workspace), "a")]);
    collecting(&mut audio.preloader, |preloader| preloader.ready(CueId(1)))
        .expect("the sound is made ready");
    done.store(0, Ordering::SeqCst);
    (audio, workspace, mix_a, mix_b, directory)
}

/// Waits until `count` opens have ended
fn opens(done: &AtomicUsize, count: usize) {
    waiting::until("the opens ending", || {
        (done.load(Ordering::SeqCst) >= count).then_some(())
    });
}

/// Syncs `audio` for as long as [`QUIET`] with `workspace`, and returns the
/// workspace and whether the voice of cue 1 never appeared
fn stayed_silent(audio: &mut Audio, workspace: Workspace) -> (bool, Workspace) {
    let mut workspace = workspace;
    let silent = waiting::quiet_for(QUIET, || {
        workspace = audio.sync(std::mem::take(&mut workspace), READY_AHEAD);
        audio.voices.contains_key(&CueId(1))
    });
    (silent, workspace)
}

/// Syncs `audio` with `workspace` until the voice of cue 1 plays on
/// `devices` devices, and returns the workspace
fn until_playing(audio: &mut Audio, workspace: Workspace, devices: usize) -> Workspace {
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

/// Renders `mixes` for as long as [`QUIET`] and returns whether no sound of
/// cue 1 got past `limit` seconds into its file
fn held_before(audio: &Audio, mixes: &mut [&mut Mix], limit: f64) -> bool {
    waiting::quiet_for(QUIET, || {
        mixes
            .iter_mut()
            .for_each(|mix| mix.render(&mut [0.0_f32; 800]));
        audio.voices[&CueId(1)]
            .positions()
            .iter()
            .any(|place| *place > limit)
    })
}
