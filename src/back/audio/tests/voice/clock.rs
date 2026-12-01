// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{BUFFER, audio, played, played_while, video};
use crate::back::Cue;

#[test]
fn clock_of_run_follows_its_sound_for_a_video_or_audio_cue() {
    // The sound is a buffer behind the clock, which holds from the second
    // sync on, since the position of the sound is where it was as the last
    // buffer began
    [("video", video()), ("audio", audio())]
        .into_iter()
        .for_each(|(kind, cue)| {
            let (last, heard) = played(cue, 2.0, &[BUFFER; 60])[59];
            assert!(heard, "{kind}");
            assert!((last - 0.59).abs() < 1e-3, "{kind}: {last}");
        });
}

#[test]
fn clock_of_run_follows_a_sound_that_loops_across_its_passes() {
    let looping = Cue {
        start: 0.01.into(),
        end: 0.09.into(),
        looping: true,
        ..video()
    };
    let played = played(looping, 0.1, &[BUFFER; 40]);
    let (last, _) = played[39];
    assert!((last - 0.39).abs() < 1e-3, "{last}");
}

#[test]
fn clock_of_run_keeps_going_once_its_sound_has_ended() {
    let played = played(video(), 0.1, &[BUFFER; 14]);
    assert!(played[..8].iter().all(|(_, heard)| *heard));
    assert!(played[12..].iter().all(|(_, heard)| !*heard));
}

#[test]
fn clock_of_run_waits_while_its_sound_stalls() {
    // Half a second in which the device takes no sound, as one that has
    // just opened can, which the clock waits through instead of running
    // ahead, so that the run cannot end before its sound
    let played = played_while(audio(), 2.0, &[BUFFER; 100], |tick| {
        !(20..70).contains(&tick)
    });
    let (last, _) = played[99];
    assert!((last - 0.49).abs() < 0.02, "{last}");
}
