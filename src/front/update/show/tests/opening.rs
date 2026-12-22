// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod focus;
mod modes;
mod problems;
mod state;

use super::*;
use crate::{front::Side, testing::cue_count};

#[test]
fn opening_brings_back_kept_changes_as_one_change_that_undo_takes_back() {
    let kept = SHOW.replace("Note", "Changed");
    let app = App::default().opened(found(Some(STORM), Some(SHOW), Some(&kept)));
    assert!(app.show.unsaved());
    let name = app.workspace.cue(CueId(1)).map(|cue| cue.name.as_str());
    assert_eq!(name, Some("Changed"));
    assert!(!app.send(Command::Undo).show.unsaved());
}

#[test]
fn opening_again_the_show_on_screen_brings_back_its_changes_on_screen() {
    let older = SHOW.replace("Note", "Older");
    let app = renamed(storm(), "Newer").opened(found(Some(STORM), Some(SHOW), Some(&older)));
    let name = app.workspace.cue(CueId(1)).map(|cue| cue.name.as_str());
    assert_eq!(name, Some("Newer"));
    assert_eq!(app.notices.told, None);
    assert!(!app.send(Command::Undo).show.unsaved());
}

#[test]
fn new_show_brings_back_the_kept_changes_of_the_untitled_show() {
    let kept = SHOW.replace("Note", "Changed");
    let app = App::default().opened(found(None, None, Some(&kept)));
    let name = app.workspace.cue(CueId(1)).map(|cue| cue.name.as_str());
    assert_eq!(name, Some("Changed"));
    assert_eq!(app.navigation.selected(), Some(CueId(1)));
}

#[test]
fn opening_a_file_that_is_not_there_starts_a_new_show_that_saving_puts_there() {
    let app = App::default().opened(found(Some("/shows/new.cinq.toml"), None, None));
    assert_eq!(app.show.name(), "new.cinq.toml");
    assert_eq!(app.workspace.lists().len(), 1);
    assert!(!app.show.unsaved());
}

#[test]
fn opening_another_show_tells_where_the_unsaved_changes_went() {
    let told = "Kept the unsaved changes to storm.cinq.toml | Control+l: open";
    let app = renamed(storm(), "Cue").opened(found(Some(CALM), Some(SHOW), None));
    assert_eq!(noted(&app).as_deref(), Some(told));
    // Also when the show opened brings back unsaved changes of its own
    let kept = SHOW.replace("Note", "Calm");
    let app = renamed(storm(), "Cue").opened(found(Some(CALM), Some(SHOW), Some(&kept)));
    assert_eq!(noted(&app).as_deref(), Some(told));
    // Without the key for a new show, whose changes only starting cinq
    // without a show brings back
    let untitled = App::default().opened(found(None, None, Some(SHOW)));
    let app = untitled.opened(found(Some(CALM), Some(SHOW), None));
    assert_eq!(
        noted(&app).as_deref(),
        Some("Kept the unsaved changes to untitled")
    );
}

#[test]
fn show_read_back_holds_what_was_written_along_with_its_kept_changes() {
    let directory = temporary();
    let file = directory.path().join("storm.cinq.toml");
    let unsaved_directory = directory.path().join("unsaved");
    write(&file, SHOW, Synced).expect("the show can be written");
    let kept = SHOW.replace("Note", "Kept");
    write(&kept_file(&unsaved_directory, Some(&file)), &kept, Cached).expect("changes can be kept");
    let keeper = Keeper::new(Some(unsaved_directory));
    let read = Read::new(Some(file), keeper.reader().as_ref());
    assert_eq!(read.text, Ok(Some(SHOW.to_owned())));
    assert_eq!(read.kept, Ok(Some(kept)));
}

/// Show file of an audio cue and a fade cue that targets it
const FADING: &str = "[[list]]\nname = \"Main\"\n\n[[list.cue]]\nid = 1\nnumber = \"1\"\nkind = \"audio\"\nname = \"Rain\"\nfile = \"rain.ogg\"\n\n[[list.cue]]\nid = 2\nnumber = \"2\"\nkind = \"fade\"\nname = \"Fade\"\ntarget = 1\n";

#[test]
fn clipboard_outlasts_the_show_but_its_cues_lose_the_targets_of_that_show() {
    let target = |app: &App| {
        app.workspace.lists()[0]
            .cues
            .last()
            .and_then(|cue| cue.target)
    };
    let copied = App::default()
        .opened(found(Some(STORM), Some(FADING), None))
        .with_selection(CueId(2))
        .with_copied(1);
    let here = copied.with_pasted(Side::Below, 1);
    assert_eq!(cue_count(&here.workspace), 3);
    // Cue that the first paste put at the end is selected
    let at_end = here.with_pasted(Side::Below, 1);
    assert_eq!(target(&at_end), Some(CueId(1)));
    // Cue 1 of the other show is not the cue 1 that the fade targeted
    let elsewhere = at_end
        .opened(found(Some(CALM), Some(FADING), None))
        .with_selection(CueId(2))
        .with_pasted(Side::Below, 1);
    assert_eq!(cue_count(&elsewhere.workspace), 3);
    assert_eq!(target(&elsewhere), None);
}

#[test]
fn a_fade_pasted_into_another_show_with_its_target_targets_the_copy() {
    let copied = App::default()
        .opened(found(Some(STORM), Some(FADING), None))
        .with_selection(CueId(1))
        .with_copied(2);
    let elsewhere = copied
        .opened(found(Some(CALM), Some(FADING), None))
        .with_selection(CueId(2))
        .with_pasted(Side::Below, 1);
    assert_eq!(
        crate::testing::targets(&elsewhere.workspace),
        [(1, None), (2, Some(1)), (3, None), (4, Some(3))]
    );
}
