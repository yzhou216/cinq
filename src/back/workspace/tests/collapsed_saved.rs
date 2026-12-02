// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn nested() -> Workspace {
    workspace(vec![
        group(1),
        within(1, audio(2)),
        within(1, group(3)),
        within(2, audio(4)),
        audio(5),
    ])
}

fn flags(workspace: &Workspace) -> Vec<bool> {
    workspace.lists()[0]
        .cues
        .iter()
        .map(|cue| cue.collapsed)
        .collect()
}

#[test]
fn groups_inside_a_collapsed_group_save_and_read_back_collapsed() {
    let text = shown(&nested().apply(collapse(&[1, 3], true)));
    assert_eq!(text.matches("collapsed = true").count(), 2);
    let read = read_back(&text);
    assert_eq!(flags(&read), [true, false, true, false, false]);
    assert_eq!(read.lists()[0].groups().shown(), [0, 4]);
}

#[test]
fn collapsed_key_of_a_cue_that_is_no_group_reads_as_false_and_is_not_written_back() {
    let text =
        shown(&nested()).replace("kind = \"audio\"\n", "kind = \"audio\"\ncollapsed = true\n");
    assert_eq!(text.matches("collapsed = true").count(), 3);
    let read = Workspace::from_show(&text, "/show").expect("the show opens");
    assert_eq!(flags(&read), [false; 5]);
    assert!(!shown(&read).contains("collapsed"));
}

#[test]
fn collapsed_group_without_cues_saves_and_reads_back_collapsed() {
    let text = shown(&workspace(vec![group(1), audio(2)]).apply(collapse(&[1], true)));
    assert_eq!(flags(&read_back(&text)), [true, false]);
}

#[test]
fn undo_leaves_the_groups_as_they_were_collapsed_or_expanded() {
    let edited = nested()
        .apply(rename(2, "Rain"))
        .apply(collapse(&[1], true));
    let undone = edited.clone().apply(Command::Undo);
    assert_eq!(flags(&undone), flags(&edited));
    let expanded = edited.apply(collapse(&[1], false));
    assert_eq!(flags(&expanded.apply(Command::Undo)), [false; 5]);
}
