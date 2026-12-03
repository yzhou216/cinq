// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns the state after a cue that sends to an output that the other show
/// lacks is copied there, with the cue list of that show empty
fn elsewhere() -> App {
    let sends: Sends = [(OutputId(1), -3.0)].into();
    let cue = Cue::new(CueId(1), "1", Kind::Audio, "Rain")
        .sends(sends)
        .build();
    let copied = after(one_list(vec![cue], Some(CueId(1))), [Message::Copy(1)]);
    App {
        workspace: fresh(Vec::new()),
        clipboard: Clipboard {
            show: copied.show.id().wrapping_add(1),
            ..copied.clipboard
        },
        navigation: copied.navigation.with_selected(None),
        ..copied
    }
}

#[test]
fn a_paste_that_show_mode_refuses_tells_nothing_of_cues_pasted() {
    let app = after(locked(elsewhere()), [Message::Paste(Place::After, 1)]);
    assert!(rows(&app).is_empty());
    assert_eq!(on_clipboard(&app), None);
}

#[test]
fn undoing_a_paste_at_the_end_selects_the_last_cue_left() {
    let app = after(
        show(Some(CueId(4))),
        [Message::Copy(1), Message::Select(CueId(12))],
    );
    let app = App {
        navigation: app.navigation.with_selected(None),
        ..app
    };
    let pasted = after(app, [Message::Paste(Place::After, 2)]);
    assert_eq!(rows(&pasted)[12..], [22, 23]);
    let undone = after(pasted, [Message::Undo(1)]);
    assert_eq!(rows(&undone).len(), 12);
    assert_eq!(undone.navigation.selected(), Some(CueId(12)));
}

#[test]
fn undoing_a_paste_from_the_other_list_goes_back_to_the_cue_it_went_below() {
    let pasted = after(
        show(Some(CueId(4))),
        [Message::Copy(1), Message::Paste(Place::After, 1)],
    );
    let away = after(pasted, [Message::SwitchList(1)]);
    assert_eq!(away.navigation.list(), 1);
    let undone = after(away, [Message::Undo(1)]);
    assert_eq!(rows(&undone).len(), 12);
    assert_eq!(undone.navigation.selected(), Some(CueId(4)));
    assert_eq!(undone.navigation.list(), 0);
}

#[test]
fn redoing_a_cut_selects_the_cue_that_takes_its_place() {
    let cut = after(show(Some(CueId(4))), [Message::Cut(1)]);
    assert_eq!(cut.navigation.selected(), Some(CueId(5)));
    let undone = after(cut, [Message::Undo(1)]);
    assert_eq!(undone.navigation.selected(), Some(CueId(4)));
    let redone = after(undone, [Message::Redo(1)]);
    assert_eq!(rows(&redone)[..4], [1, 2, 3, 5]);
    assert_eq!(redone.navigation.selected(), Some(CueId(5)));
}

#[test]
fn redoing_a_paste_selects_the_first_cue_pasted_again() {
    let pasted = after(
        show(Some(CueId(4))),
        [Message::Copy(2), Message::Paste(Place::After, 1)],
    );
    let redone = after(pasted, [Message::Undo(1), Message::Redo(1)]);
    assert_eq!(rows(&redone)[3..7], [4, 22, 23, 5]);
    assert_eq!(redone.navigation.selected(), Some(CueId(22)));
}

#[test]
fn cutting_the_last_cues_leaves_the_selection_on_the_last_cue_that_stays() {
    let cut = after(show(Some(CueId(11))), [Message::Cut(5)]);
    assert_eq!(rows(&cut).len(), 10);
    assert_eq!(cut.navigation.selected(), Some(CueId(10)));
    let undone = after(cut, [Message::Undo(1)]);
    assert_eq!(undone.navigation.selected(), Some(CueId(11)));
}

#[test]
fn cutting_every_cue_of_a_list_and_pasting_them_back_puts_the_first_on_standby() {
    let app = after(
        show(Some(CueId(20))),
        [Message::SwitchList(1), Message::Cut(5)],
    );
    assert!(app.workspace.lists()[1].cues.is_empty());
    assert_eq!(app.navigation.selected(), None);
    let pasted = after(app, [Message::Paste(Place::After, 1)]);
    let list = &pasted.workspace.lists()[1];
    assert_eq!(list.cues.len(), 2);
    assert_eq!(list.standby, list.cues.first().map(|cue| cue.id));
}

#[test]
fn a_fade_pasted_after_its_target_was_cut_tells_that_it_lost_the_target() {
    let fade = Cue::new(CueId(2), "2", Kind::Fade, "Fade")
        .target(CueId(1))
        .build();
    let app = after(
        one_list(vec![audio(1), fade, audio(3)], Some(CueId(2))),
        [
            Message::Select(CueId(1)),
            Message::Cut(1),
            Message::Select(CueId(2)),
            Message::Copy(1),
            Message::Paste(Place::After, 1),
        ],
    );
    assert_eq!(crate::testing::targets(&app.workspace)[1], (4, None));
    let said = format!("{:?} {}", on_clipboard(&app), noticed(&app));
    assert!(said.contains("dropped 1 target"), "{said}");
}
