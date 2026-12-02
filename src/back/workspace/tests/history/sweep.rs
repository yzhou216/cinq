// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::Revision;

/// Returns the show that the sweeps start from: two lists, groups three
/// deep, a fade that targets a cue, and standby on the sixth cue
fn base(played_out: bool) -> Workspace {
    let fade = Cue::new(CueId(7), "7", Kind::Fade, "Fade")
        .target(CueId(1))
        .build();
    let shown = lists_of(vec![
        vec![
            audio(1),
            group(2),
            within(1, audio(3)),
            within(1, group(4)),
            within(2, audio(5)),
            audio(6),
            fade,
            audio(8),
        ],
        vec![audio(20), audio(21)],
    ])
    .apply(move_standby(6));
    if played_out {
        shown
            .apply(Command::Go { list: 1 })
            .apply(Command::Go { list: 1 })
    } else {
        shown
    }
}

/// Returns what a show holds that undo must bring back: its file, standby of
/// each list, and revision
fn state(workspace: &Workspace) -> (String, Vec<Option<CueId>>, Revision) {
    (
        shown(workspace),
        workspace.lists().iter().map(|list| list.standby).collect(),
        workspace.revision(),
    )
}

fn commands(base: &Workspace) -> Vec<(String, Command)> {
    let every = [1, 2, 3, 4, 5, 6, 7, 8, 20, 21];
    let copies = |id: u32| -> Vec<Cue> {
        base.cue(CueId(id))
            .map(|cue| base.copied(cue))
            .into_iter()
            .collect()
    };
    let named = |what: &str, id: u32, command: Command| (format!("{what} {id}"), command);
    every
        .into_iter()
        .flat_map(|id| {
            let at = Place::After(CueId(id));
            let above = Place::Before(CueId(id));
            [
                named("delete", id, delete(&[id])),
                named("cut", id, Command::Cut(cue_ids(&[id]))),
                named("indent", id, Command::Indent(cue_ids(&[id]))),
                named("outdent", id, Command::Outdent(cue_ids(&[id]))),
                named("paste after", id, paste(copies(id), at)),
                named("paste before", id, paste(copies(id), above)),
                named("add after", id, add(0, Kind::Audio, at)),
                named("add group before", id, add(0, Kind::Group, above)),
                named("target", id, edit(id, Edit::Target(Some(CueId(3))))),
                named("level", id, edit(id, Edit::Level(-6.0))),
            ]
            .into_iter()
            .chain(
                [-9, -2, -1, 1, 2, 9].map(|by| named(&format!("move by {by}"), id, moving(id, by))),
            )
        })
        .chain([
            ("delete 1 and 2".to_owned(), delete(&[1, 2])),
            ("delete 3 and 5".to_owned(), delete(&[3, 5])),
            ("delete 5 to 7".to_owned(), delete(&[5, 6, 7])),
            ("delete across lists".to_owned(), delete(&[6, 20])),
            (
                "cut all".to_owned(),
                Command::Cut(cue_ids(&[1, 2, 6, 7, 8, 20, 21])),
            ),
            (
                "paste at the end".to_owned(),
                paste([2, 6].into_iter().flat_map(copies).collect(), Place::End),
            ),
        ])
        .collect()
}

#[test]
fn undo_and_redo_of_every_kind_of_change_return_the_show_and_its_revision() {
    let failures: Vec<String> = [false, true]
        .into_iter()
        .map(base)
        .flat_map(|base| {
            commands(&base)
                .into_iter()
                .filter_map(move |(what, command)| {
                    let before = state(&base);
                    let done = base.clone().apply(command);
                    (shown(&done) != shown(&base)).then_some(())?;
                    let after = state(&done);
                    let undone = done.apply(Command::Undo);
                    let redone = undone.clone().apply(Command::Redo);
                    let wrong = (state(&undone) != before)
                        .then_some("undo")
                        .into_iter()
                        .chain((state(&redone) != after).then_some("redo"))
                        .collect::<Vec<_>>();
                    (!wrong.is_empty()).then(|| format!("{what}: {wrong:?}"))
                })
        })
        .collect();
    assert_eq!(failures, Vec::<String>::new());
}

#[test]
fn undo_and_redo_of_two_changes_in_a_row_return_the_show_each_time() {
    let seconds = |base: &Workspace| -> Vec<Command> {
        vec![
            delete(&[6]),
            moving(8, -2),
            Command::Indent(cue_ids(&[6])),
            paste(
                base.cue(CueId(1))
                    .map(|cue| base.copied(cue))
                    .into_iter()
                    .collect(),
                Place::End,
            ),
            add(0, Kind::Audio, Place::After(CueId(3))),
        ]
    };
    let failures: Vec<String> = [false, true]
        .into_iter()
        .map(base)
        .flat_map(|base| {
            let seconds = seconds(&base);
            commands(&base).into_iter().flat_map(move |(what, first)| {
                let (base, seconds) = (base.clone(), seconds.clone());
                seconds
                    .into_iter()
                    .enumerate()
                    .filter_map(move |(which, second)| {
                        let one = base.clone().apply(first.clone());
                        let two = one.clone().apply(second);
                        (shown(&one) != shown(&base) && shown(&two) != shown(&one)).then_some(())?;
                        let back = two.clone().apply(Command::Undo).apply(Command::Undo);
                        let again = back.clone().apply(Command::Redo).apply(Command::Redo);
                        let wrong = (shown(&back) != shown(&base))
                            .then_some("undo")
                            .into_iter()
                            .chain((shown(&again) != shown(&two)).then_some("redo"))
                            .collect::<Vec<_>>();
                        (!wrong.is_empty()).then(|| format!("{what} then {which}: {wrong:?}"))
                    })
            })
        })
        .collect();
    assert_eq!(failures, Vec::<String>::new());
}
