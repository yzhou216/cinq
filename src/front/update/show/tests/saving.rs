// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod files;
mod moving;
mod results;

use super::{super::saving::survivingly, *};

#[test]
fn show_changed_and_changed_back_has_nothing_to_save() {
    let app = storm();
    assert!(!app.show.unsaved());
    let changed = renamed(app, "Cue");
    assert!(changed.show.unsaved());
    assert!(!changed.send(Command::Undo).show.unsaved());
}

#[test]
fn saving_leaves_unsaved_only_the_changes_made_since() {
    let new = App::default()
        .opened(found(None, None, None))
        .send(Command::Add {
            list: 0,
            kind: Kind::Memo,
            at: Place::End,
            count: 1,
        });
    let file = "/shows/new.cinq.toml";
    let save = saving(&new, file);
    let after = renamed(new, "Later").saved(save);
    assert_eq!(after.show.name(), "new.cinq.toml");
    assert!(after.show.unsaved());
    let again = saving(&after, file);
    assert!(!after.saved(again).show.unsaved());
}

#[test]
fn undo_and_redo_move_the_show_between_saved_and_unsaved() {
    let changed = renamed(storm(), "Cue");
    let undone = changed.send(Command::Undo);
    assert!(!undone.show.unsaved());
    assert!(undone.send(Command::Redo).show.unsaved());
}

#[test]
fn undo_after_saving_makes_the_show_unsaved_and_redo_saved() {
    let changed = renamed(storm(), "Cue");
    let save = saving(&changed, STORM);
    let saved = changed.saved(save);
    assert!(!saved.show.unsaved());
    let undone = saved.send(Command::Undo);
    assert!(undone.show.unsaved());
    assert!(!undone.send(Command::Redo).show.unsaved());
}

#[test]
fn change_made_while_saving_stays_unsaved_until_the_next_save() {
    let changed = renamed(storm(), "Cue");
    let save = saving(&changed, STORM);
    let later = renamed(changed, "Later").saved(save);
    assert!(later.show.unsaved());
    let again = saving(&later, STORM);
    assert!(!later.saved(again).show.unsaved());
}

#[test]
fn edit_that_changes_nothing_leaves_the_version_and_the_notice_alone() {
    let app = App {
        notices: storm().notices.with_told(Some("Saved".to_owned())),
        ..storm()
    };
    let same = app.send(Command::Edit(CueId(1), Edit::Name("Note".to_owned())));
    assert!(!same.show.unsaved());
    assert_eq!(same.notices.told.as_deref(), Some("Saved"));
    let changed = renamed(same, "Cue");
    assert!(changed.show.unsaved());
    assert_eq!(changed.notices.told, None);
}
