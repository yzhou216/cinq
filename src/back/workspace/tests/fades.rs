// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::LOUDEST;

/// Returns a fade cue that fades cue 1 to `to` dB over `seconds` and leaves
/// it playing
fn toward(id: u32, to: f32, seconds: f32) -> Cue {
    Cue::new(CueId(id), id.to_string(), Kind::Fade, "Fade")
        .target(CueId(1))
        .level(to)
        .duration(seconds)
        .stop_target(false)
        .build()
}

#[test]
fn undo_of_a_level_edit_at_the_loudest_level_gives_back_the_level_before() {
    let raised = workspace(vec![continuing(1), toward(2, 6.0, 1.0)])
        .apply(GO)
        .apply(Command::Tick(2.0));
    assert_eq!(level(&raised, 1), Some(6.0));
    let loudest = raised.apply(edit(1, Edit::Level(LOUDEST)));
    assert_eq!(level(&loudest, 1), Some(LOUDEST));
    assert_eq!(level(&loudest.apply(Command::Undo), 1), Some(6.0));
}

#[test]
fn undo_of_a_level_edit_that_left_a_stopping_run_leaves_it_again() {
    let fading = workspace(vec![continuing(1), fade_out(2)])
        .apply(GO)
        .apply(Command::Tick(1.0))
        .apply(edit(1, Edit::Level(-6.0)))
        .apply(Command::Stop(CueId(2)));
    assert_eq!(level(&fading, 1), Some(-15.0));
    assert_eq!(level(&fading.apply(Command::Undo), 1), Some(-15.0));
}

#[test]
fn picture_under_a_fade_that_does_not_stop_it_is_not_fading() {
    let shown = workspace(vec![continued(picture(1)), fade_under(2)])
        .apply(GO)
        .apply(Command::Tick(1.0));
    assert_eq!(shown.active_of(CueId(1)).unwrap().fade, None);
}

#[test]
fn fade_that_leaves_its_cue_playing_does_not_take_over_from_one_that_stops_it() {
    let workspace = workspace(vec![continuing(1), fade_out(2), fade_under(3)])
        .apply(GO)
        .apply(Command::Tick(1.0))
        .apply(GO)
        .apply(Command::Tick(1.0));
    let fade = workspace.active_of(CueId(1)).and_then(|active| active.fade);
    assert_eq!(
        fade.map(|fade| (fade.to, fade.then_stop)),
        Some((SILENCE, true))
    );
    assert_eq!(level(&workspace, 1), Some(-30.0));
}

#[test]
fn fade_up_moves_in_a_straight_line_from_where_a_duck_left_the_level() {
    let ducked = workspace(vec![
        continuing(1),
        toward(2, -20.0, 1.0),
        toward(3, LOUDEST, 4.0),
    ])
    .apply(GO)
    .apply(Command::Tick(2.0));
    assert_eq!(level(&ducked, 1), Some(-20.0));
    let halfway = ducked.apply(GO).apply(Command::Tick(2.0));
    assert_eq!(level(&halfway, 1), Some(-4.0));
    let done = halfway.apply(Command::Tick(2.0));
    let active = done.active_of(CueId(1)).expect("the cue plays on");
    assert_eq!((active.level, active.fade.is_none()), (LOUDEST, true));
}

#[test]
fn level_edit_of_a_fade_cue_leaves_the_fade_that_a_newer_fade_took_over() {
    let taken = workspace(vec![
        continuing(1),
        toward(2, -20.0, 4.0),
        toward(3, -40.0, 4.0),
    ])
    .apply(GO)
    .apply(Command::Tick(1.0))
    .apply(GO)
    .apply(Command::Tick(1.0));
    let edited = taken.apply(edit(2, Edit::Level(-10.0)));
    let fade = edited.active_of(CueId(1)).and_then(|active| active.fade);
    assert_eq!(fade.map(|fade| fade.to), Some(-40.0));
}

#[test]
fn redo_of_a_clamped_level_edit_and_of_one_that_left_a_run_goes_as_the_edit_did() {
    let clamped = workspace(vec![continuing(1), toward(2, 6.0, 1.0)])
        .apply(GO)
        .apply(Command::Tick(2.0))
        .apply(edit(1, Edit::Level(LOUDEST)));
    let again = clamped.apply(Command::Undo).apply(Command::Redo);
    assert_eq!(level(&again, 1), Some(LOUDEST));
    let left = workspace(vec![continuing(1), fade_out(2)])
        .apply(GO)
        .apply(Command::Tick(1.0))
        .apply(edit(1, Edit::Level(-6.0)))
        .apply(Command::Stop(CueId(2)));
    let redone = left.apply(Command::Undo).apply(Command::Redo);
    assert_eq!(level(&redone, 1), Some(-15.0));
}

#[test]
fn undo_of_a_level_edit_leaves_out_nothing_for_a_run_that_fired_after_it() {
    let raised = workspace(vec![audio(1), toward(2, 6.0, 1.0), start_cue(3, 1)])
        .apply(GO)
        .apply(GO)
        .apply(Command::Tick(2.0));
    assert_eq!(level(&raised, 1), Some(6.0));
    let loudest = raised.apply(edit(1, Edit::Level(LOUDEST)));
    assert_eq!(level(&loudest, 1), Some(LOUDEST));
    let again = loudest.apply(GO).apply(Command::Tick(0.0));
    assert_eq!(level(&again, 1), Some(LOUDEST));
    assert_eq!(level(&again.apply(Command::Undo), 1), Some(0.0));
}

#[test]
fn undo_of_level_edits_joined_across_a_new_run_leaves_out_nothing_for_it() {
    let loudest = workspace(vec![audio(1), toward(2, 6.0, 1.0), start_cue(3, 1)])
        .apply(GO)
        .apply(GO)
        .apply(Command::Tick(2.0))
        .apply(edit(1, Edit::Level(LOUDEST)))
        .apply(GO)
        .apply(Command::Tick(0.0));
    let lowered = loudest.apply(edit(1, Edit::Level(6.0)));
    assert_eq!(level(&lowered, 1), Some(6.0));
    let undone = lowered.apply(Command::Undo);
    assert_eq!(level(&undone, 1), Some(0.0));
    assert_eq!(level(&undone.apply(Command::Redo), 1), Some(6.0));
}
