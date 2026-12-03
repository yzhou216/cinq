// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::Change;

/// Returns what the status bar tells of `redo`, an edit of cue 1 that took no part of the show
fn edited(redo: Edit) -> String {
    let workspace = fresh(vec![memo(1)]);
    let undo = Edit::Name(String::new());
    change(
        &workspace,
        &Change::Edited {
            cue: CueId(1),
            undo,
            redo,
            unfollowed: None,
        },
    )
    .to_string()
}

#[test]
fn every_edit_is_told_by_the_setting_it_changed() {
    [
        (Edit::Number("2".into()), "changed the number of cue 1"),
        (Edit::Name("x".into()), "changed the name of cue 1"),
        (Edit::File("a.ogg".into()), "changed the file of cue 1"),
        (Edit::Start(1.0.into()), "changed the start of cue 1"),
        (Edit::End(1.0.into()), "changed the end of cue 1"),
        (Edit::Loop(true), "changed whether cue 1 loops"),
        (Edit::Target(None), "changed the target of cue 1"),
        (Edit::Notes("n".into()), "changed the notes of cue 1"),
        (Edit::PreWait(1.0.into()), "changed the pre-wait of cue 1"),
        (Edit::Duration(1.0.into()), "changed the duration of cue 1"),
        (Edit::PostWait(1.0.into()), "changed the post-wait of cue 1"),
        (
            Edit::Advance(Advance::Continue),
            "changed what follows cue 1",
        ),
        (Edit::Level(-3.0), "changed the level of cue 1"),
        (
            Edit::StopTarget(true),
            "changed whether cue 1 stops its target",
        ),
        (
            Edit::Light(InstrumentId(1), Some(50.0)),
            "changed the light levels of cue 1",
        ),
        (
            Edit::Destination("a".into()),
            "changed the destination of cue 1",
        ),
        (Edit::Message("m".into()), "changed the message of cue 1"),
    ]
    .into_iter()
    .for_each(|(edit, told)| assert_eq!(edited(edit.clone()), told, "{edit:?}"));
}

#[test]
fn a_refused_time_is_told_to_read_as_zero_or_as_empty() {
    [
        (
            Edit::Start("soon".to_owned().into()),
            "changed the start of cue 1 to zero",
        ),
        (
            Edit::PreWait((-2.0).into()),
            "changed the pre-wait of cue 1 to zero",
        ),
        (
            Edit::Duration((-2.0).into()),
            "changed the duration of cue 1 to zero",
        ),
        (
            Edit::PostWait((-2.0).into()),
            "changed the post-wait of cue 1 to zero",
        ),
        (
            Edit::End((-2.0).into()),
            "changed the end of cue 1 to empty",
        ),
        (
            Edit::LoopStart((-2.0).into()),
            "changed the loop start of cue 1 to empty",
        ),
        (
            Edit::LoopEnd((-2.0).into()),
            "changed the loop end of cue 1 to empty",
        ),
    ]
    .into_iter()
    .for_each(|(edit, told)| assert_eq!(edited(edit.clone()), told, "{edit:?}"));
}
