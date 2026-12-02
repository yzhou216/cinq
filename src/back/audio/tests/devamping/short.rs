// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::{Media, audio::probe};

/// Returns how many seconds later than its devamp cue planned the sound of
/// a run leaves a loop of `length` seconds that starts at half a second, for
/// a devamp cue that acts a second into the run
fn late_by(length: f32) -> f64 {
    let to = 0.5 + length;
    let (directory, workspace) = vamp(RATE, 3.0, (0.5, to), 0.0);
    // The cue knows what the decoder reads ahead, as it does once its file has
    // loaded
    let probed = probe(&directory.path().join("silence.wav")).expect("the file can be played");
    let workspace = workspace.apply(loaded(
        1,
        "silence.wav",
        Media::Loaded {
            duration: probed.duration,
            sound: Some(probed.duration),
            ahead: probed.ahead,
        },
    ));
    let (rig, before) = Rig::start(&directory, workspace).run(43, go_at(42));
    let planned = rig
        .workspace
        .active_of(CueId(1))
        .and_then(|active| active.sound())
        .and_then(|clip| clip.looping)
        .and_then(|section| section.released)
        .expect("the devamp cue let the run go on");
    let (_, after) = rig.run(120, |_, workspace| workspace);
    let left = before
        .iter()
        .chain(&after)
        .position(|seen| seen.position > f64::from(to) + 1e-3)
        .expect("the sound leaves its loop");
    (left + 1) as f64 * TICK - planned
}

#[test]
fn a_loop_of_a_tenth_of_a_second_goes_round_no_more_than_once_more_after_its_devamp() {
    let late = late_by(0.1);
    assert!(late < 0.1 + 2.0 * TICK, "left {late} seconds late");
}

#[test]
fn a_loop_shorter_than_a_tick_goes_round_no_more_than_once_more_after_its_devamp() {
    let late = late_by(0.02);
    assert!(late < 0.02 + 2.0 * TICK, "left {late} seconds late");
}
