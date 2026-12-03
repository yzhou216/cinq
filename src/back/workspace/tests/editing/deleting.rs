// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn deleting_the_last_cue_on_standby_moves_standby_past_the_end() {
    let workspace = workspace(vec![audio(1), audio(2)])
        .apply(move_standby(2))
        .apply(delete(&[2]));
    assert_eq!(workspace.lists()[0].standby, None);
}

#[test]
fn deleting_cues_together_moves_standby_to_the_first_cue_that_stays() {
    let workspace = workspace(vec![audio(1), audio(2), audio(3), audio(4), audio(5)])
        .apply(move_standby(2))
        .apply(delete(&[4, 2, 3]));
    assert_eq!(ids(&workspace), [1, 5]);
    assert_eq!(standby(&workspace), Some(5));
    let undone = workspace.apply(Command::Undo);
    assert_eq!(
        (ids(&undone), standby(&undone)),
        (vec![1, 2, 3, 4, 5], Some(2))
    );
}

#[test]
fn deleting_cues_of_two_lists_together_keeps_each_standby_in_its_list() {
    let workspace = lists_of(vec![
        vec![audio(1), audio(2)],
        vec![audio(3), audio(4), audio(5)],
    ])
    .apply(delete(&[2, 3, 4]));
    assert_eq!(
        [0, 1].map(|list| standby_of(&workspace, list)),
        [Some(1), Some(5)]
    );
}

/// Returns the number of the memo cue that goes to the end after `others`
#[test]
fn commands_for_cues_and_lists_that_are_not_there_change_nothing() {
    let gone = CueId(9);
    let commands = [
        Command::Go { list: 9 },
        Command::Stop(gone),
        Command::Start(gone),
        Command::Hold(gone),
        Command::Resume(gone),
        Command::GoTo(gone),
        move_standby_in(9, 1),
        add(9, Kind::Memo, Place::End),
        Command::Paste {
            list: 9,
            cues: vec![audio(1)],
            at: Place::End,
            identity: Identity::Restored,
        },
        delete(&[9]),
        Command::Cut(vec![gone]),
        moving(9, 1),
        Command::Indent(vec![gone]),
        Command::Outdent(vec![gone]),
        collapse(&[9], true),
        rename(9, "Gone"),
        Command::Heard {
            cue: gone,
            run: 1,
            played: 1.0,
        },
        loaded(9, "sound.ogg", sound(10.0)),
        Command::Undo,
        Command::Redo,
        Command::Tick(0.0),
    ];
    let before = workspace(vec![audio(1), audio(2)]).apply(GO);
    commands.into_iter().for_each(|command| {
        let after = before.clone().apply(command.clone());
        assert_eq!(shown(&after), shown(&before), "{command:?}");
        assert_eq!(running(&after), running(&before), "{command:?}");
        assert_eq!(standby(&after), standby(&before), "{command:?}");
        assert!(after.undoable().is_none(), "{command:?}");
    });
}
