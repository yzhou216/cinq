// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{outputs::rename_output, *};
use crate::back::{Change, Turn};

#[test]
fn show_mode_leaves_only_moves_of_standby_to_undo() {
    let show = workspace(vec![audio(1), audio(2)])
        .apply(rename(1, "Storm"))
        .apply(move_standby(2))
        .apply(Command::ShowMode(true))
        .apply(Command::Undo);
    assert_eq!(standby(&show), Some(1));
    let locked = show.apply(Command::Undo);
    assert_eq!(name(&locked, 1), Some("Storm"));
    assert!(locked.undoable().is_none());
}

#[test]
fn go_forgets_the_moves_of_the_standby_it_moves_on() {
    let played = workspace(vec![audio(1), audio(2), audio(3)])
        .apply(move_standby(2))
        .apply(GO);
    assert!(played.undoable().is_none());
    assert_eq!(standby(&played.apply(Command::Undo)), Some(3));
}

#[test]
fn latest_change_follows_what_was_done_undone_and_redone_last() {
    let turn = |workspace: &Workspace| workspace.latest_change().map(|(turn, _)| turn);
    let done = workspace(vec![audio(1)]);
    assert_eq!(turn(&done), None);
    let done = done.apply(rename(1, "Storm"));
    assert_eq!(turn(&done), Some(Turn::Done));
    let undone = done.apply(Command::Undo);
    assert_eq!(turn(&undone), Some(Turn::Undone));
    let redone = undone.clone().apply(Command::Redo);
    assert_eq!(turn(&redone), Some(Turn::Redone));
    let renewed = undone.apply(edit(1, Edit::Level(-6.0)));
    assert_eq!(turn(&renewed), Some(Turn::Done));
}

#[test]
fn latest_change_names_the_change_that_undo_acts_on() {
    let undone = workspace(vec![audio(1)])
        .apply(rename(1, "Storm"))
        .apply(Command::Undo);
    assert!(matches!(
        undone.latest_change(),
        Some((Turn::Undone, Change::Edited { redo: Edit::Name(name), .. })) if name == "Storm"
    ));
}

#[test]
fn change_names_the_cue_it_concerns_unless_it_concerns_none() {
    let base = || workspace(vec![audio(1), audio(2), audio(3)]);
    let cue = |workspace: Workspace| {
        workspace
            .latest_change()
            .and_then(|(_, change)| change.cue())
            .map(|id| id.0)
    };
    assert_eq!(cue(base().apply(rename(2, "Storm"))), Some(2));
    assert_eq!(cue(base().apply(moving(3, -1))), Some(3));
    assert_eq!(cue(base().apply(delete(&[3, 2]))), Some(2));
    let new = base().next_cue_id().map(|id| id.0);
    assert_eq!(cue(base().apply(add(0, Kind::Memo, Place::End))), new);
    assert_eq!(cue(base().apply(move_standby(3))), None);
}

#[test]
fn an_ended_run_of_edits_leaves_the_next_edit_of_the_setting_a_change_of_its_own() {
    let typed = workspace(vec![audio(1)])
        .apply(rename(1, "S"))
        .apply(rename(1, "St"))
        .apply(Command::EndRun)
        .apply(rename(1, "Sto"))
        .apply(rename(1, "Storm"));
    let first = typed.apply(Command::Undo);
    assert_eq!(name(&first, 1), Some("St"));
    assert_eq!(name(&first.apply(Command::Undo), 1), Some("Sound"));
    // Ending a run that is not there changes nothing, and later edits join
    let calm = workspace(vec![audio(1)])
        .apply(Command::EndRun)
        .apply(rename(1, "S"))
        .apply(rename(1, "St"));
    assert_eq!(name(&calm.apply(Command::Undo), 1), Some("Sound"));
}

#[test]
fn edits_of_one_setting_of_an_output_end_their_run_as_well() {
    let two = workspace(vec![audio(1)])
        .apply(rename_output(1, "S"))
        .apply(rename_output(1, "St"))
        .apply(Command::EndRun)
        .apply(rename_output(1, "Sta"))
        .apply(rename_output(1, "Stage"));
    let first = two.apply(Command::Undo);
    assert_eq!(first.outputs()[0].name, "St");
    assert_eq!(first.apply(Command::Undo).outputs()[0].name, "Main");
}
