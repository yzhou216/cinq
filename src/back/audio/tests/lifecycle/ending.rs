// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::{
    super::{
        devamping::vamp,
        fakes::{Gate, sounds},
        voice::{audio, fired_promising},
    },
    Opens, hung, opens, stayed_silent, until_playing, with,
};
use crate::back::{Command, CueId, READY_AHEAD, Workspace, workspace::tests::GO};

#[test]
fn a_file_that_opens_after_its_cue_has_ended_starts_no_sound() {
    let (_directory, workspace) = fired_promising(audio(), 0.5, 0.5);
    let (gate, done) = (Gate::closed(), Opens::default());
    let (mut audio, mut mix) = hung(&gate, &done, &workspace);
    let workspace = audio.sync(workspace, READY_AHEAD);
    gate.holds(1);
    let ended = audio.sync(workspace.apply(Command::Tick(20.0)), READY_AHEAD);
    assert!(
        ended.active_of(CueId(1)).is_none(),
        "the clock ends a run whose sound has not started"
    );
    assert!(!audio.preloader.hurrying());
    gate.release();
    opens(&done, 1);
    let (silent, _) = stayed_silent(&mut audio, ended);
    assert!(silent);
    assert_eq!(sounds(&mut mix), 0);
}

#[test]
fn the_show_closing_while_the_file_opens_starts_no_sound_and_the_next_show_plays_its_own() {
    let (_first, first) = fired_promising(audio(), 2.0, 2.0);
    let (_second, second) = fired_promising(audio(), 1.0, 1.0);
    let (gate, done) = (Gate::closed(), Opens::default());
    let opens_begun = Arc::new(AtomicUsize::new(0));
    let (held, counted, begun) = (
        gate.clone(),
        Arc::clone(&done.ended),
        Arc::clone(&opens_begun),
    );
    let open = done.decoders.opener();
    // Only the first open, which is the first show's, hangs
    let (mut audio, mut mix) = with(
        move |wanted| {
            if begun.fetch_add(1, Ordering::SeqCst) == 0 {
                held.pass();
            }
            let made = open(wanted);
            counted.fetch_add(1, Ordering::SeqCst);
            made
        },
        &first,
    );
    audio.sync(first, READY_AHEAD);
    // The hanging open must be the first show's, which a thread that is slow to
    // start would hand to the second show's
    gate.holds(1);
    audio.sync(Workspace::default(), READY_AHEAD);
    // The second show fires its cue, which has the same identity and run
    let second = until_playing(&mut audio, second, 1);
    assert_eq!(sounds(&mut mix), 1);
    gate.release();
    opens(&done, opens_begun.load(Ordering::SeqCst));
    let (_, _) = stayed_silent(&mut audio, second);
    assert_eq!(
        sounds(&mut mix),
        1,
        "the sound of the first show is not added"
    );
}

/// Returns whether the sound of a looping cue, whose file opens after the
/// clock has played a second of the run, still loops, where a devamp cue has
/// or has not let it go on before
fn loops_after_hang(devamped: bool) -> bool {
    let (_directory, workspace) = vamp(8000, 2.5, (0.5, 1.5), 0.0);
    let (gate, done) = (Gate::closed(), Opens::default());
    let (mut audio, _mix) = hung(&gate, &done, &workspace);
    let workspace = audio.sync(workspace, READY_AHEAD);
    gate.holds(1);
    let workspace = if devamped {
        workspace.apply(GO)
    } else {
        workspace
    };
    let workspace = audio.sync(workspace.apply(Command::Tick(1.0)), READY_AHEAD);
    gate.release();
    until_playing(&mut audio, workspace, 1);
    audio.voices[&CueId(1)].looped()
}

#[test]
fn a_loop_whose_devamp_came_while_the_file_opened_does_not_loop_once_it_sounds() {
    assert!(loops_after_hang(false), "the control loops");
    assert!(!loops_after_hang(true));
}
