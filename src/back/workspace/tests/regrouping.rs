// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns the seconds that the cue list shows left of a run
fn left(workspace: &Workspace, id: u32) -> f64 {
    match phase_of(workspace, id) {
        Some(Phase::Running { remaining }) => remaining,
        other => panic!("cue {id} is {other:?}"),
    }
}

#[test]
fn group_shows_the_time_left_of_the_cues_it_still_holds_once_one_leaves_it() {
    let fired = workspace(vec![
        group(1),
        within(1, audio(2)),
        within(1, pre_waiting(5.0, audio(3))),
    ])
    .apply(GO);
    assert_eq!(left(&fired, 1), 15.0);
    let out = fired.apply(Command::Outdent(cue_ids(&[3])));
    assert_eq!(running(&out), [1, 2, 3]);
    assert_eq!(left(&out, 1), 10.0);
}

#[test]
fn group_shows_the_time_left_of_a_cue_that_moved_into_it_while_it_plays() {
    let fired = workspace(vec![group(1), within(1, audio(2)), audio(3)])
        .apply(GO)
        .apply(Command::Tick(4.0))
        .apply(move_standby(3))
        .apply(GO);
    assert_eq!(running(&fired), [1, 2, 3]);
    let in_it = fired.apply(Command::Indent(cue_ids(&[3])));
    assert!(left(&in_it, 1) >= left(&in_it, 3), "{in_it:?}");
}

#[test]
fn selection_across_groups_indents_each_cue_one_level_in_one_change() {
    let list = workspace(vec![
        group(1),
        within(1, audio(2)),
        group(3),
        within(1, audio(4)),
        audio(5),
    ]);
    let indented = list.clone().apply(Command::Indent(cue_ids(&[2, 4, 5])));
    assert_rows(&indented, &[1, 2, 3, 4, 5], &[0, 1, 0, 1, 1]);
    let undone = indented.apply(Command::Undo);
    assert_eq!(depths(&undone), depths(&list));
    assert!(undone.undoable().is_none());
}

#[test]
fn selection_across_groups_outdents_each_cue_below_its_own_group() {
    let list = workspace(vec![
        group(1),
        within(1, audio(2)),
        within(1, audio(3)),
        group(4),
        within(1, audio(5)),
        audio(6),
    ]);
    let out = list.clone().apply(Command::Outdent(cue_ids(&[2, 5])));
    assert_rows(&out, &[1, 3, 2, 4, 5, 6], &[0, 1, 0, 0, 0, 0]);
    assert_eq!(depths(&out.apply(Command::Undo)), depths(&list));
}

#[test]
fn last_cue_of_a_group_goes_out_and_comes_back_with_standby_where_it_was() {
    let list = workspace(vec![group(1), within(1, audio(2))]).apply(move_standby(2));
    let out = list.clone().apply(Command::Outdent(cue_ids(&[2])));
    assert_rows(&out, &[1, 2], &[0, 0]);
    assert_eq!(standby(&out), Some(2));
    let undone = out.apply(Command::Undo);
    assert_eq!(raw_depths(&undone), raw_depths(&list));
    assert_eq!(standby(&undone), Some(2));
}

#[test]
fn cut_of_the_last_cue_of_a_group_undoes_into_the_group_with_standby() {
    let list = workspace(vec![group(1), within(1, audio(2))]).apply(move_standby(2));
    let cut = list.apply(Command::Cut(cue_ids(&[2])));
    assert_eq!(standby(&cut), None);
    let undone = cut.apply(Command::Undo);
    assert_rows(&undone, &[1, 2], &[0, 1]);
    assert_eq!(standby(&undone), Some(2));
}

#[test]
fn paste_beside_a_collapsed_group_nested_in_another_lands_beside_it() {
    let list = workspace(vec![
        group(1),
        within(1, group(2)),
        within(2, audio(3)),
        within(1, audio(4)),
    ])
    .apply(collapse(&[2], true));
    let beside = list
        .clone()
        .apply(paste(vec![audio(9)], Place::After(CueId(2))));
    assert_rows(&beside, &[1, 2, 3, 5, 4], &[0, 1, 2, 1, 1]);
    let end = workspace(vec![group(1), within(1, group(2)), within(2, audio(3))])
        .apply(collapse(&[2], true))
        .apply(paste(vec![audio(9)], Place::End));
    assert_rows(&end, &[1, 2, 3, 4], &[0, 1, 2, 1]);
}

#[test]
fn clipboard_of_a_cue_pasted_into_an_empty_group_below_it_goes_in() {
    let list = workspace(vec![group(1), audio(2)]);
    let pasted = list.apply(paste(vec![audio(9)], Place::After(CueId(1))));
    assert_rows(&pasted, &[1, 3, 2], &[0, 1, 0]);
}

#[test]
fn group_cut_from_inside_another_pastes_back_one_level_below_the_group() {
    let list = workspace(vec![
        group(1),
        within(1, group(2)),
        within(2, audio(3)),
        audio(4),
    ]);
    let clip: Vec<Cue> = [2, 3]
        .iter()
        .filter_map(|&id| list.cue(CueId(id)))
        .cloned()
        .collect();
    let cut = list.apply(Command::Cut(cue_ids(&[2])));
    assert_rows(&cut, &[1, 4], &[0, 0]);
    let back = cut.apply(paste(clip, Place::After(CueId(1))));
    assert_rows(&back, &[1, 2, 3, 4], &[0, 1, 2, 0]);
}
