// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn moving_standby_after_an_undo_leaves_the_change_to_redo() {
    let undone = workspace(vec![audio(1), audio(2), audio(3)])
        .apply(rename(1, "Storm"))
        .apply(Command::Undo)
        .apply(move_standby(3));
    assert!(undone.redoable().is_some());
    assert_eq!(name(&undone.apply(Command::Redo), 1), Some("Storm"));
}

#[test]
fn moving_standby_after_an_undo_drops_the_move_of_standby_that_redo_held() {
    let undone = workspace(vec![audio(1), audio(2), audio(3)])
        .apply(rename(1, "Storm"))
        .apply(move_standby(2))
        .apply(Command::Undo)
        .apply(Command::Undo)
        .apply(move_standby(3));
    let redone = undone.apply(Command::Redo);
    assert_eq!(name(&redone, 1), Some("Storm"));
    assert_eq!(standby(&redone), Some(3));
    assert!(redone.redoable().is_none());
}

#[test]
fn moves_of_one_cue_in_a_row_through_groups_make_one_change() {
    let start = nested();
    let rows = |workspace: &Workspace| (shown(workspace), raw_depths(workspace));
    let moved = (0..8).fold(start.clone(), |workspace, _| workspace.apply(moving(6, -1)));
    assert_ne!(rows(&moved), rows(&start));
    let undone = moved.clone().apply(Command::Undo);
    assert_eq!(rows(&undone), rows(&start));
    assert_eq!(rows(&undone.apply(Command::Redo)), rows(&moved));
    let down = (0..8).fold(start.clone(), |workspace, _| workspace.apply(moving(1, 1)));
    assert_eq!(rows(&down.apply(Command::Undo)), rows(&start));
}

#[test]
fn edits_of_two_cues_in_a_row_are_changes_of_their_own() {
    let typed = workspace(vec![audio(1), audio(2)])
        .apply(rename(1, "Rain"))
        .apply(rename(2, "Wind"))
        .apply(rename(1, "Hail"));
    let undone = typed.apply(Command::Undo);
    assert_eq!(
        (name(&undone, 1), name(&undone, 2)),
        (Some("Rain"), Some("Wind"))
    );
}

#[test]
fn a_run_of_typing_that_a_cut_interrupts_is_two_changes() {
    let typed = workspace(vec![audio(1), audio(2)])
        .apply(rename(1, "S"))
        .apply(delete(&[2]))
        .apply(Command::Undo)
        .apply(rename(1, "St"));
    let undone = typed.apply(Command::Undo);
    assert_eq!(ids(&undone), [1, 2]);
    assert_eq!(name(&undone, 1), Some("S"));
}

#[test]
fn undoing_the_deletion_of_a_cue_that_a_fade_targets_leaves_the_fade_on_it() {
    let shown = workspace(vec![audio(1), fade_out(2)]);
    let deleted = shown.apply(delete(&[1]));
    assert_eq!(target_of(&deleted, 2), Some(CueId(1)));
    let undone = deleted.apply(Command::Undo);
    assert_eq!(target_of(&undone, 2), Some(CueId(1)));
    assert!(undone.problems().next().is_none());
}

#[test]
fn a_fade_pasted_alone_into_the_same_show_keeps_its_target_while_it_is_there() {
    let shown = workspace(vec![audio(1), fade_out(2)]);
    let cues = vec![shown.copied(shown.cue(CueId(2)).expect("the fade"))];
    let pasted = shown.apply(paste(cues, Place::End));
    assert_eq!(targets(&pasted)[2], (3, Some(1)));
}
