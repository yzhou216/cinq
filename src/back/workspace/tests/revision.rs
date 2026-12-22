// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn undo_and_redo_return_to_the_revision_that_the_show_had() {
    let start = workspace(vec![audio(1), audio(2)]);
    let first = start.revision();
    let edited = start.apply(rename(1, "Thunder")).apply(delete(&[2]));
    let second = edited.revision();
    assert_ne!(first, second);
    let once = edited.apply(Command::Undo);
    assert_ne!(once.revision(), first);
    assert_ne!(once.revision(), second);
    let undone = once.apply(Command::Undo);
    assert_eq!(undone.revision(), first);
    let redone = undone.apply(Command::Redo).apply(Command::Redo);
    assert_eq!(redone.revision(), second);
}

#[test]
fn change_after_undo_is_a_revision_of_its_own() {
    let start = workspace(vec![audio(1)]);
    let first = start.revision();
    let edited = start.apply(rename(1, "Thunder"));
    let second = edited.revision();
    let again = edited.apply(Command::Undo).apply(rename(1, "Rain"));
    assert_ne!(again.revision(), first);
    assert_ne!(again.revision(), second);
    assert_eq!(again.apply(Command::Undo).revision(), first);
}

#[test]
fn edit_that_changes_nothing_leaves_the_revision_alone() {
    let start = workspace(vec![audio(1)]);
    let first = start.revision();
    assert_eq!(start.apply(rename(1, "Sound")).revision(), first);
}

#[test]
fn edits_in_a_row_that_end_where_they_began_leave_the_revision_alone() {
    let start = workspace(vec![audio(1)]);
    let first = start.revision();
    let typed = start.apply(rename(1, "Thunder")).apply(rename(1, "Sound"));
    assert_eq!(typed.revision(), first);
}

#[test]
fn playback_and_standby_leave_the_revision_alone() {
    let start = workspace(vec![audio(1), audio(2), audio(3)]).apply(rename(1, "Thunder"));
    let first = start.revision();
    let moved = start.apply(move_standby(3));
    assert_eq!(moved.revision(), first);
    // Undo takes back the move of standby first, then the edit below it
    let undone = moved.clone().apply(Command::Undo);
    assert_eq!(undone.revision(), first);
    let edit_undone = undone.apply(Command::Undo);
    assert_ne!(edit_undone.revision(), first);
    assert_eq!(edit_undone.apply(Command::Redo).revision(), first);
    let played = moved.apply(GO).apply(Command::Tick(0.5));
    assert_eq!(played.revision(), first);
}

#[test]
fn collapsing_and_expanding_a_group_makes_and_leaves_a_revision() {
    let start = workspace(vec![group(1), within(1, audio(2)), group(3), audio(4)]);
    let first = start.revision();
    let collapsed = start.apply(collapse(&[1], true));
    let one = collapsed.revision();
    assert_ne!(one, first);
    // A group that is collapsed already, and a cue that is no group
    let again = collapsed.clone().apply(collapse(&[1, 4], true));
    assert_eq!(again.revision(), one);
    let both = collapsed.apply(collapse(&[3], true));
    assert_ne!(both.revision(), one);
    let expanded = both.apply(collapse(&[1, 3], false));
    assert_eq!(expanded.revision(), first);
}

#[test]
fn a_revision_without_folds_stays_as_groups_collapse_but_moves_with_an_edit() {
    let start = workspace(vec![group(1), within(1, audio(2))]);
    let first = start.revision().without_folds();
    let collapsed = start.apply(collapse(&[1], true));
    assert_eq!(collapsed.revision().without_folds(), first);
    let renamed = collapsed.apply(rename(2, "Thunder"));
    assert_ne!(renamed.revision().without_folds(), first);
}

#[test]
fn undo_does_not_return_a_collapsed_show_to_the_revision_before() {
    let start = workspace(vec![group(1), audio(2)]);
    let first = start.revision();
    let changed = start
        .apply(rename(2, "Thunder"))
        .apply(collapse(&[1], true));
    let undone = changed.apply(Command::Undo);
    assert_ne!(undone.revision(), first);
    assert_eq!(undone.apply(collapse(&[1], false)).revision(), first);
}

#[test]
fn bringing_back_kept_changes_is_a_revision_that_undo_takes_back() {
    let start = workspace(vec![audio(1)]);
    let first = start.revision();
    let kept = start.clone().apply(rename(1, "Thunder"));
    let restored = start.apply(Command::Restore(
        kept.lists().to_vec(),
        kept.outputs().to_vec(),
        kept.patch().to_vec(),
    ));
    assert_ne!(restored.revision(), first);
    assert_eq!(restored.apply(Command::Undo).revision(), first);
}

#[test]
fn show_mode_that_refuses_an_edit_leaves_the_revision_alone() {
    let locked = workspace(vec![audio(1)]).apply(Command::ShowMode(true));
    let first = locked.revision();
    assert_eq!(locked.apply(rename(1, "Thunder")).revision(), first);
}
