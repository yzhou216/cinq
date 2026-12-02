// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn raining() -> App {
    storm()
        .send(Command::Add {
            list: 0,
            kind: Kind::Audio,
            at: Place::End,
            count: 1,
        })
        .send(Command::Edit(CueId(2), Edit::File("rain.ogg".to_owned())))
}

#[test]
fn show_saved_in_another_directory_finds_its_relative_files_from_there() {
    let app = storm();
    let save = saving(&app, "/elsewhere/storm.cinq.toml");
    let moved = app.saved(save);
    let chosen = moved
        .workspace
        .file_name_of(Path::new("/elsewhere/sounds/rain.ogg"));
    assert_eq!(chosen, "sounds/rain.ogg");
    let typed = moved.send(Command::Edit(CueId(1), Edit::File("rain.ogg".to_owned())));
    let cue = typed.workspace.cue(CueId(1)).expect("the cue is there");
    assert_eq!(typed.workspace.file_directory(cue), Path::new("/elsewhere"));
}

#[test]
fn names_relative_to_the_old_directory_keep_their_files() {
    let app = raining();
    let save = saving(&app, "/elsewhere/storm.cinq.toml");
    let moved = app.saved(save);
    let cue = moved.workspace.cue(CueId(2)).expect("the cue is there");
    assert_eq!(cue.file_name(), Some("../shows/rain.ogg"));
    assert_eq!(
        moved.workspace.file_directory(cue),
        Path::new("/elsewhere/../shows")
    );
    assert!(!moved.show.unsaved());
    let text = moved.workspace.show(Some(Path::new("/elsewhere")));
    assert!(text.contains("file = \"../shows/rain.ogg\""), "{text}");
}

#[test]
fn names_that_changed_leave_no_undo_to_bring_the_old_ones_back() {
    let app = raining();
    let save = saving(&app, "/elsewhere/storm.cinq.toml");
    assert!(app.workspace.undoable().is_some());
    let moved = app.saved(save);
    assert!(moved.workspace.undoable().is_none());
    assert!(!moved.show.unsaved());
    let edited = renamed(moved, "Cue");
    assert!(edited.show.unsaved());
    assert!(!edited.send(Command::Undo).show.unsaved());
}

#[test]
fn names_that_stay_the_same_keep_their_undo() {
    let app = storm();
    let save = saving(&app, "/elsewhere/storm.cinq.toml");
    let changed = renamed(app, "Cue");
    assert!(changed.saved(save).workspace.undoable().is_some());
}
