// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::iter;

use kira::{
    AudioManager,
    backend::mock::MockBackend,
    sound::{
        EndPosition, FromFileError, Region,
        streaming::{StreamingSoundData, StreamingSoundHandle},
    },
};

use super::{
    collecting,
    devamping::{Decoding, FRAMES, RATE, vamp},
    mock_manager, silence_at, upcoming,
    voice::target,
};
use crate::{
    back::{
        Command, CueId, READY_AHEAD, Workspace,
        audio::sound::{
            mixer::Mixer,
            preload::{Ask, Preloader},
            voice::Voice,
        },
        workspace::tests::GO,
    },
    waiting,
};

/// Starts the sound of the cue that [`vamp`] fires, which loops from 1 to 2
/// seconds into a file of 4, on a mixer that [`Mix`](super::super::sound::mixer::Mix)
/// renders, as a run that has played `played` seconds, and returns the voice
/// with the seconds of sound that it still has after `rendered` seconds.
/// Kira's decoder thread may run behind the mixer on a busy machine, and a
/// sound without decoded frames waits instead of moving on, so a sound that
/// `ends` is rendered on until it has stopped, for as long as the tests wait.
fn opened_at(played: f64, rendered: f64, ends: bool) -> (bool, bool) {
    let (directory, workspace) = vamp(8000, 4.0, (1.0, 2.0), 0.0);
    let workspace = workspace
        .apply(Command::Tick(played.min(0.4)))
        .apply(GO)
        .apply(Command::Tick((played - 0.4).max(0.0)));
    let active = workspace.active_of(CueId(1)).expect("the cue runs");
    let clip = active.sound().expect("the cue has sound");
    let (mut mixer, mut mix) = Mixer::bench(2, 2, 8000, 16);
    let targets = vec![target("a", &mut mixer)];
    let voice = Voice::open(targets, &directory.path().join("silence.wav"), active, clip)
        .expect("the sound starts");
    let mut render = || mix.render(&mut [0.0_f32; 512]);
    (0..(rendered * 8000.0 / 256.0) as usize).for_each(|_| render());
    let heard = || voice.heard(active, |_| true).is_some();
    if ends {
        waiting::until("the sound stopping", || {
            render();
            (!heard()).then_some(())
        });
    }
    (voice.looped(), heard())
}

#[test]
fn a_voice_opened_past_the_last_pass_has_no_loop_and_plays_to_the_end() {
    // Released at 2 seconds, so that the last pass begins at 1 second: the
    // sound plays from 1.2 seconds to the end of the file at 4 seconds
    assert_eq!(opened_at(1.2, 3.2, true), (false, false));
}

#[test]
fn a_voice_opened_before_the_last_pass_keeps_its_loop() {
    assert_eq!(opened_at(0.4, 3.2, false), (true, true));
}

#[test]
fn a_run_devamped_in_its_pre_wait_still_takes_the_sound_made_ready() {
    let (_directory, waiting) = vamp(8000, 2.5, (0.5, 1.5), 1.0);
    let asks = |workspace: &Workspace| -> Vec<Ask> {
        upcoming(workspace, &workspace.ahead(), READY_AHEAD, |_| vec![None])
            .into_iter()
            .filter(|ask| ask.cue == CueId(1))
            .collect()
    };
    let mut preloader = Preloader::new();
    preloader.want(asks(&waiting));
    collecting(&mut preloader, |preloader| preloader.ready(CueId(1)))
        .expect("the sound is made ready");
    let devamped = waiting.apply(GO);
    let after = asks(&devamped);
    let released = after[0].wanted.clone();
    assert!(
        released
            .clip
            .looping
            .is_some_and(|section| section.released.is_some()),
        "the devamp cue has let the run go on"
    );
    preloader.want(after);
    assert!(
        preloader.ready(CueId(1)),
        "the sound is still wanted once the run is let go on"
    );
    assert!(
        matches!(preloader.take(CueId(1), &None, &released), Some(Ok(_))),
        "the run takes it"
    );
}

/// Plays one step of the backend, waits until the decoder has read ahead
/// again as far as it does, and returns what the test then knows of it, with
/// where in its file the sound is
fn advanced(
    manager: &mut AudioManager<MockBackend>,
    sound: &StreamingSoundHandle<FromFileError>,
    decoding: Decoding,
) -> (Decoding, f64) {
    let backend = manager.backend_mut();
    backend.on_start_processing();
    backend.process();
    (decoding.played(false).filled(), sound.position())
}

/// Plays the sound of a loop from 1 to 3 seconds in a file of 4, from 2.4
/// seconds, on the mock backend, and takes the loop away once the sound is
/// `frames` frames short of the end of the loop, with the decoder as far
/// ahead as it runs, which each step waits for.  Returns how many times the
/// sound went back.
fn wraps_after_taking_the_loop_away(frames: usize) -> usize {
    let mut manager = mock_manager(RATE, FRAMES);
    let (decoder, decoding) = Decoding::of(&silence_at(4.0, RATE));
    let mut sound = manager
        .play(
            StreamingSoundData::from_decoder(decoder)
                .loop_region(Region {
                    start: 1.0.into(),
                    end: EndPosition::Custom(3.0.into()),
                })
                .start_position(2.4),
        )
        .expect("the sound plays");
    // What the test knows of the decoder, which each step takes and puts back
    let mut kept = Some(decoding.filled());
    let mut step = |sound: &StreamingSoundHandle<FromFileError>| {
        let decoding = kept.take().expect("each step puts the decoding back");
        let (decoding, position) = advanced(&mut manager, sound, decoding);
        kept = Some(decoding);
        position
    };
    let target = 3.0 - frames as f64 / f64::from(RATE);
    let before: Vec<f64> = iter::repeat_with(|| step(&sound))
        .take_while(|position| *position < target)
        .collect();
    sound.set_loop_region(None);
    let after: Vec<f64> = (0..20).map(|_| step(&sound)).collect();
    before
        .iter()
        .chain(&after)
        .collect::<Vec<_>>()
        .windows(2)
        .filter(|pair| *pair[1] < *pair[0] - 0.5)
        .count()
}

#[test]
fn a_sound_leaves_its_loop_only_at_a_pass_end_that_its_decoder_has_not_passed() {
    // Kira decodes 16384 frames ahead of the sound, which is 0.34 seconds
    // here: taking the loop away less than that before its end is too late
    // to stop the pass, and a little more than that is early enough
    assert_eq!(wraps_after_taking_the_loop_away(10_000), 1);
    assert_eq!(wraps_after_taking_the_loop_away(20_000), 0);
}
