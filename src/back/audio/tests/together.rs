// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The devices of a cue, which start together where their sounds are ready
//! and play in step where one joins late

use super::{
    fakes::{Gate, patch},
    joining::gated,
    routing::{on_both, readied, started},
};
use crate::{
    back::{Command, CueId, READY_AHEAD, workspace::tests::GO},
    waiting,
};

#[test]
fn a_cue_made_ready_for_two_devices_asks_for_a_sound_on_each() {
    let (mut audio, workspace, _mix_a, _mix_b, _directory) = on_both();
    audio.patch = patch(&workspace);
    let workspace = workspace.apply(Command::Standby {
        list: 0,
        cue: Some(CueId(1)),
    });
    let devices: Vec<_> = audio
        .upcoming_on(&workspace, &workspace.ahead(), READY_AHEAD)
        .into_iter()
        .map(|ask| (ask.cue, ask.device))
        .collect();
    assert_eq!(
        devices,
        [
            (CueId(1), Some("a".to_owned())),
            (CueId(1), Some("b".to_owned()))
        ]
    );
}

#[test]
fn a_cue_made_ready_on_two_devices_starts_both_in_the_first_sync_at_one_position() {
    let (mut audio, workspace, _mix_a, _mix_b, _directory) = on_both();
    let workspace = started(&mut audio, workspace, 2);
    let workspace = readied(&mut audio, workspace);
    audio.sync(workspace.apply(GO), READY_AHEAD);
    let at = audio.voices[&CueId(1)].positions();
    assert!(
        at.len() == 2 && (at[0] - at[1]).abs() < 1e-6 && at[0] < 0.05,
        "both sounds start at the start of the clip: {at:?}"
    );
    assert!(
        !audio.preloader.hurrying(),
        "no file was opened for the run"
    );
}

#[test]
fn a_device_that_joins_late_starts_where_the_run_is_at_the_sync_that_places_it() {
    let gate = Gate::default();
    let (mut audio, workspace, mut mix_a, _mix_b, _directory) = gated(&gate);
    gate.close();
    // GO starts the first device, and the file of the second hangs
    let workspace = (0..3).fold(workspace, |workspace, _| audio.sync(workspace, READY_AHEAD));
    assert_eq!(audio.voices[&CueId(1)].keys().len(), 1);
    // The run plays on, past where it was when the open began
    let led = waiting::until("the sound playing on", || {
        mix_a.render(&mut [0.0_f32; 800]);
        audio.voices[&CueId(1)]
            .positions()
            .first()
            .copied()
            .filter(|place| *place > 0.3)
    });
    gate.release();
    waiting::until("the sound joining", || {
        audio.sync(workspace.clone(), READY_AHEAD);
        (audio.voices[&CueId(1)].keys().len() == 2).then_some(())
    });
    let at = audio.voices[&CueId(1)].positions();
    assert!(
        at[1] >= led && (at[1] - at[0]).abs() < 0.02,
        "{at:?} after {led}"
    );
}
