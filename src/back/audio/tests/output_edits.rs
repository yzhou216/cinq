// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    fakes::{MAIN, SUB},
    routing::{after_a_frame, on_both, started},
};
use crate::back::{Channels, Command, OutputEdit, READY_AHEAD};

#[test]
fn renaming_an_output_or_changing_what_new_cues_send_leaves_the_sound_playing() {
    let (mut audio, workspace, mut mix_a, mut mix_b, _directory) = on_both();
    let workspace = started(&mut audio, workspace, 2);
    let edits = [
        OutputEdit::Name("Front".to_owned()),
        OutputEdit::NewCues(Some(-6.0)),
    ];
    edits.into_iter().fold(workspace, |workspace, edit| {
        audio.sync(workspace.apply(Command::EditOutput(SUB, edit)), READY_AHEAD)
    });
    assert_eq!(
        (after_a_frame(&mut mix_a), after_a_frame(&mut mix_b)),
        (1, 1)
    );
}

#[test]
fn deleting_an_output_that_a_cue_plays_on_leaves_the_sound_on_the_other_playing() {
    let (mut audio, workspace, mut mix_a, _mix_b, _directory) = on_both();
    let workspace = started(&mut audio, workspace, 2);
    audio.sync(
        workspace.apply(Command::DeleteOutputs(vec![SUB])),
        READY_AHEAD,
    );
    assert_eq!(after_a_frame(&mut mix_a), 1);
}

#[test]
fn undoing_a_move_to_far_channels_leaves_the_sound_on_the_other_device_playing() {
    let (mut audio, workspace, _mix_a, mut mix_b, _directory) = on_both();
    let workspace = started(&mut audio, workspace, 2);
    let wider = Command::EditOutput(MAIN, OutputEdit::Channels(Channels::Stereo(11, 12)));
    let moved = audio.sync(workspace.apply(wider), READY_AHEAD);
    let undone = audio.sync(moved.apply(Command::Undo), READY_AHEAD);
    audio.sync(undone, READY_AHEAD);
    assert_eq!(after_a_frame(&mut mix_b), 1);
}
