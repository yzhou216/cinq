// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod decoding;
mod devamped;
mod looping;
mod paused;
mod short;

use std::fs;

use kira::{
    AudioManager,
    backend::mock::MockBackend,
    sound::{PlaybackState, streaming::StreamingSoundData},
};
use tempfile::TempDir;

pub(super) use self::decoding::Decoding;
use super::{mock_manager, saved, silence_at, voice::audio};
use crate::{
    back::{
        Active, Command, Cue, CueId, Workspace,
        audio::sound::voice::{Voice, clipped},
        workspace::tests::{GO, devamp_cue},
    },
    testing::{fresh, loaded, sound},
};

/// Frames a second of the mock backend of kira, which plays one tick of sound
/// each time a test lets it
pub(super) const RATE: u32 = 48_000;

/// Seconds that the workspace moves on in each step of a test
const TICK: f64 = 0.025;

/// Frames in one step, which is one tick at `RATE`
pub(super) const FRAMES: usize = 1200;

/// Returns a directory with a file of `seconds` of silence at `rate`, and
/// the workspace in which GO has fired an audio cue that loops from `from`
/// to `to` in that file, with a devamp cue after it
pub(super) fn vamp(
    rate: u32,
    seconds: f32,
    (from, to): (f32, f32),
    pre_wait: f32,
) -> (TempDir, Workspace) {
    let (directory, _) = saved("silence.wav", &silence_at(seconds, rate));
    let cue = Cue {
        pre_wait: pre_wait.into(),
        looping: true,
        loop_start: from.into(),
        loop_end: to.into(),
        ..audio()
    };
    let workspace = fresh(vec![cue, devamp_cue(2, 1)])
        .directory(directory.path())
        .apply(loaded(1, "silence.wav", sound(seconds)))
        .apply(GO);
    (directory, workspace)
}

/// What a test sees after a step
#[derive(Clone, Copy)]
struct Seen {
    /// Where in its file the sound is
    position: f64,
    /// Seconds that the run has played, while it runs
    played: Option<f64>,
    /// Whether the sound still plays
    heard: bool,
    /// Whether the voice tells that the sound stopped early
    cut: bool,
}

/// Run and its sound in a mock backend
struct Rig {
    manager: AudioManager<MockBackend>,
    workspace: Workspace,
    voice: Voice,
    decoding: Decoding,
}

impl Rig {
    /// Starts the sound of cue 1, which runs in `workspace`, as one opened
    /// where the run is.  Its file holds silence, which a decoder that the
    /// test can wait on stands in for, so that the thread of the decoder
    /// never starves the sound on a busy machine.
    fn start(directory: &TempDir, workspace: Workspace) -> Self {
        let mut manager = mock_manager(RATE, FRAMES);
        let active = workspace.active_of(CueId(1)).expect("the cue runs");
        let clip = active.sound().expect("the cue has sound");
        let wav = fs::read(directory.path().join("silence.wav")).expect("the file reads");
        let (decoder, decoding) = Decoding::of(&wav);
        let data = StreamingSoundData::from_decoder(decoder);
        let sound = manager
            .play(clipped(data, clip, active.played(), 0.0))
            .expect("the sound plays");
        let voice = Voice::of(sound, active);
        Self {
            manager,
            workspace,
            voice,
            decoding: decoding.filled(),
        }
    }

    /// Moves the clock and the sound on one tick and syncs the voice as the
    /// audio does, once the decoder has read ahead again as far as it does
    fn stepped(self) -> (Self, Seen) {
        let Self {
            mut manager,
            workspace,
            voice,
            decoding,
        } = self;
        let ticked = workspace.apply(Command::Tick(TICK));
        let backend = manager.backend_mut();
        backend.on_start_processing();
        backend.process();
        let paused = voice.state() == Some(PlaybackState::Paused);
        let decoding = decoding.played(paused).filled();
        let active = ticked.active_of(CueId(1)).copied();
        let voice = active.iter().fold(voice, Voice::followed);
        let heard = active
            .as_ref()
            .and_then(|active| voice.heard(active, |_| true));
        let cut = active.as_ref().is_some_and(|active| {
            let clip = active.sound().expect("the cue has sound");
            let ends = ticked.cue(CueId(1)).and_then(|cue| cue.sound_ends(clip));
            ends.is_some_and(|ends| voice.cut_short(clip, ends, |_| true))
        });
        let workspace = heard.clone().into_iter().fold(ticked, Workspace::apply);
        let seen = Seen {
            position: voice.position().expect("the voice has a sound"),
            played: workspace.active_of(CueId(1)).map(Active::played),
            heard: heard.is_some(),
            cut,
        };
        (
            Self {
                manager,
                workspace,
                voice,
                decoding,
            },
            seen,
        )
    }

    /// Steps `steps` times, and before step `index` lets `act` change the
    /// workspace
    fn run(self, steps: usize, act: impl Fn(usize, Workspace) -> Workspace) -> (Self, Vec<Seen>) {
        (0..steps).fold((self, Vec::new()), |(rig, seen), index| {
            let (rig, now) = Self {
                workspace: act(index, rig.workspace),
                ..rig
            }
            .stepped();
            (rig, seen.into_iter().chain([now]).collect())
        })
    }
}

fn go_at(step: usize) -> impl Fn(usize, Workspace) -> Workspace {
    move |index, workspace| {
        if index == step {
            workspace.apply(GO)
        } else {
            workspace
        }
    }
}

/// Returns how many times the sound went back, as at the end of a loop pass
fn wraps(seen: &[Seen]) -> usize {
    seen.windows(2)
        .filter(|pair| pair[1].position < pair[0].position - 0.5)
        .count()
}

/// Returns the most that the clock of the run is off the time that the sound
/// has played
fn drift(seen: &[Seen]) -> f64 {
    seen.iter()
        .enumerate()
        .filter_map(|(index, seen)| Some((seen.played? - (index + 1) as f64 * TICK).abs()))
        .fold(0.0, f64::max)
}
