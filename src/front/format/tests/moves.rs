// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn standby_moved_by_the_operator_is_told_by_the_cue_or_the_end() {
    let shown = fresh(vec![memo(1), memo(2)]);
    let moved = |cue| told(&shown.clone().apply(Command::Standby { list: 0, cue }));
    assert_eq!(moved(Some(CueId(2))), "moved standby to cue 2");
    assert_eq!(moved(None), "moved standby past the end");
}

#[test]
fn cues_moved_into_or_out_of_groups_are_told_by_the_cue_or_by_how_many() {
    let shown = fresh(vec![group(1), memo(2), memo(3)]);
    let ids = |ids: &[u32]| ids.iter().copied().map(CueId).collect::<Vec<_>>();
    let one = shown.clone().apply(Command::Indent(ids(&[2])));
    assert_eq!(told(&one), "moved cue 2 into a group");
    let both = shown.apply(Command::Indent(ids(&[2, 3])));
    assert_eq!(told(&both), "moved 2 cues into groups");
    assert_eq!(
        told(&both.clone().apply(Command::Outdent(ids(&[2])))),
        "moved cue 2 out of a group"
    );
    assert_eq!(
        told(&both.apply(Command::Outdent(ids(&[2, 3])))),
        "moved 2 cues out of groups"
    );
}

#[test]
fn bringing_back_unsaved_changes_is_told_so() {
    let kept = fresh(vec![memo(9)]);
    let restored = fresh(vec![memo(1)]).apply(Command::Restore(
        kept.lists().to_vec(),
        kept.outputs().to_vec(),
        kept.patch().to_vec(),
    ));
    assert_eq!(told(&restored), "brought back the unsaved changes");
}
