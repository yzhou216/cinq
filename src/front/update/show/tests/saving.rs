// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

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
fn failed_saving_leaves_the_changes_unsaved() {
    let changed = renamed(storm(), "Cue");
    let failed = Saved {
        result: Err("disk full".to_owned()),
        ..saving(&changed, STORM)
    };
    let app = changed.saved(failed);
    assert!(app.show.unsaved());
    assert_eq!(
        app.problems.file.as_deref(),
        Some("Cannot save storm.cinq.toml: disk full")
    );
    assert_eq!(
        app.notices.told.as_deref(),
        Some("Cannot save: disk full"),
        "the bar answers the key too, without the name that stands at its left"
    );
}

#[cfg(unix)]
#[test]
fn refused_save_tells_its_kind_without_paths_or_error_numbers() {
    use std::os::unix::fs::PermissionsExt;
    let directory = temporary();
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o500))
        .expect("the directory can be made read only");
    let file = directory.path().join("storm.cinq.toml");
    let refused = write(&file, "text", false);
    // Restored first, so that the directory can go
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o700))
        .expect("the directory can be restored");
    // Root writes anywhere, so that nothing is refused
    if let Err(error) = refused {
        assert_eq!(
            crate::front::update::show::saving::refused(&file, &error),
            "permission denied"
        );
    }
}

#[test]
fn save_that_ends_after_another_show_opens_leaves_that_show_alone() {
    let changed = renamed(storm(), "Cue");
    let save = saving(&changed, STORM);
    let calm = changed.opened(found(Some(CALM), Some(SHOW), None));
    let saved = calm.show.saved;
    let after = calm.saved(save);
    assert_eq!(after.show.name(), "calm.cinq.toml");
    assert_eq!(after.show.saved, saved);
    assert!(!after.show.unsaved());
}

#[test]
fn chosen_file_gets_the_ending_of_a_show_whatever_toml_ending_it_has() {
    [
        ("storm", STORM),
        ("storm.toml", STORM),
        ("storm.cinq.toml", STORM),
        // Darwin may add a toml to the ending that the operator typed
        ("storm.toml.toml", STORM),
        ("storm.cinq.toml.toml", STORM),
        ("storm.v2", "/shows/storm.v2.cinq.toml"),
        ("storm.v2.cinq.toml", "/shows/storm.v2.cinq.toml"),
        ("storm.cinq", "/shows/storm.cinq.cinq.toml"),
        (".toml", "/shows/.toml.cinq.toml"),
    ]
    .into_iter()
    .for_each(|(chosen, saved)| {
        assert_eq!(
            with_extension(&Path::new("/shows").join(chosen)),
            Path::new(saved),
            "{chosen}"
        );
    });
}

#[cfg(unix)]
#[test]
fn saving_keeps_the_permissions_of_the_show_and_the_link_to_it() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let directory = temporary();
    let show = directory.path().join("storm.cinq.toml");
    fs::write(&show, SHOW).expect("the show can be written");
    fs::set_permissions(&show, fs::Permissions::from_mode(0o640))
        .expect("the permissions can be set");
    let link = directory.path().join("link.cinq.toml");
    symlink(&show, &link).expect("the link can be made");
    write(&link, "changed", true).expect("the show can be saved");
    assert_eq!(fs::read_to_string(&show).ok().as_deref(), Some("changed"));
    assert!(fs::symlink_metadata(&link).is_ok_and(|metadata| metadata.file_type().is_symlink()));
    let mode = fs::metadata(&show).map(|metadata| metadata.permissions().mode() & 0o777);
    assert_eq!(mode.ok(), Some(0o640));
}

#[cfg(unix)]
#[test]
fn saving_through_a_link_to_a_file_that_is_not_there_creates_that_file() {
    use std::os::unix::fs::symlink;

    let directory = temporary();
    let show = directory.path().join("storm.cinq.toml");
    let middle = directory.path().join("middle.cinq.toml");
    let link = directory.path().join("link.cinq.toml");
    symlink("storm.cinq.toml", &middle).expect("the link can be made");
    symlink("middle.cinq.toml", &link).expect("the link can be made");
    write(&link, "changed", true).expect("the show can be saved");
    assert_eq!(fs::read_to_string(&show).ok().as_deref(), Some("changed"));
    assert!(fs::symlink_metadata(&link).is_ok_and(|metadata| metadata.file_type().is_symlink()));
}

#[test]
fn saving_ends_the_failure_to_open_whether_it_succeeds_or_fails() {
    let broken =
        || App::default().opened(found(Some("/shows/big.cinq.toml"), Some("[[list"), None));
    assert!(broken().problems.open_failed);
    let file = "/shows/other.cinq.toml";
    let succeeded = broken().saved(saving(&broken(), file));
    assert!(!succeeded.problems.open_failed && succeeded.problems.file.is_none());
    let failed = Saved {
        result: Err("disk full".to_owned()),
        ..saving(&broken(), file)
    };
    let failed = broken().saved(failed);
    assert!(!failed.problems.open_failed && failed.problems.file.is_some());
}

#[test]
fn saving_tells_only_that_it_saved_since_the_bar_names_the_show() {
    let app = renamed(storm(), "Cue");
    let save = saving(&app, "/shows/storm.cinq.toml");
    let told = app.saved(save).notices.told;
    assert_eq!(told.as_deref(), Some("Saved"));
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

#[test]
fn saving_writes_the_text_that_the_file_holds_and_marks_the_show_saved() {
    let directory = temporary();
    let file = directory.path().join("storm.cinq.toml");
    let changed = renamed(storm(), "Cue");
    let messages = run(changed.save_to(file.clone()));
    let [Message::Saved(saved)] = messages.as_slice() else {
        panic!("saving gives one answer");
    };
    assert_eq!(saved.result, Ok(()));
    assert_eq!(
        fs::read_to_string(&file).ok(),
        Some(changed.workspace.show(file.parent()))
    );
    assert!(!changed.saved(saved.clone()).show.unsaved());
}

#[test]
fn panic_while_saving_tells_a_failure_to_save() {
    let changed = renamed(storm(), "Cue");
    let result = survivingly(|| panic!("no such cue"));
    assert_eq!(result, Err("no such cue".to_owned()));
    let failed = Saved {
        result,
        ..saving(&changed, STORM)
    };
    let app = changed.saved(failed);
    assert!(app.show.unsaved());
    assert_eq!(
        app.problems.file.as_deref(),
        Some("Cannot save storm.cinq.toml: no such cue")
    );
}

#[test]
fn older_save_ending_late_leaves_the_newer_result_standing() {
    let first = renamed(storm(), "One");
    let older = Saved {
        serial: 1,
        ..saving(&first, STORM)
    };
    let second = renamed(first, "Two");
    let newer = Saved {
        serial: 2,
        ..saving(&second, STORM)
    };
    let app = second.saved(newer.clone()).saved(older.clone());
    assert!(
        !app.show.unsaved(),
        "the older revision does not mark it back"
    );

    let failed = Saved {
        result: Err("disk full".to_owned()),
        ..newer
    };
    let app = renamed(storm(), "Two").saved(failed).saved(older);
    assert!(
        app.show.unsaved(),
        "the older success does not mark it clean"
    );
    assert_eq!(
        app.problems.file.as_deref(),
        Some("Cannot save storm.cinq.toml: disk full")
    );
}
