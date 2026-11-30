// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const BRING_BACK: &str = "Cannot bring back the unsaved changes to storm.cinq.toml: ";

/// Show file with a key that no show has
const MISTYPED: &str = "[[list]]\nname = \"Main\"\n[[list.cue]]\nid = 1\nlevl = -10.0\n";

fn note(app: &App) -> &str {
    app.problems.file.as_deref().unwrap_or_default()
}

/// Checks that the show on screen is the saved one and that opening it did
/// not fail
fn assert_saved_show_on_screen(app: &App) {
    let name = app.workspace.cue(CueId(1)).map(|cue| cue.name.as_str());
    assert_eq!(name, Some("Note"));
    assert!(!app.show.unsaved());
    assert_eq!(app.show.name(), "storm.cinq.toml");
    assert!(!app.problems.open_failed);
}

#[test]
fn kept_changes_that_are_not_a_show_are_told_in_one_line_and_the_saved_show_opens() {
    let app = App::default().opened(found(Some(STORM), Some(SHOW), Some("not = [toml")));
    assert!(note(&app).starts_with(BRING_BACK), "{}", note(&app));
    assert_eq!(note(&app).lines().count(), 1, "{}", note(&app));
    assert_saved_show_on_screen(&app);
    assert_eq!(app.notices.told, None);
}

#[test]
fn kept_changes_with_a_key_that_is_not_known_are_told_by_the_key() {
    let app = App::default().opened(found(Some(STORM), Some(SHOW), Some(MISTYPED)));
    assert_eq!(
        app.problems.file.as_deref(),
        Some(format!("{BRING_BACK}line 5, column 1: unknown field `levl`").as_str())
    );
    assert_saved_show_on_screen(&app);
}

#[test]
fn kept_changes_that_cannot_be_read_are_told_by_why_and_the_saved_show_opens() {
    let mut read = found(Some(STORM), Some(SHOW), None);
    read.kept = Err("permission denied".to_owned());
    let app = App::default().opened(read);
    assert_eq!(
        app.problems.file.as_deref(),
        Some(format!("{BRING_BACK}permission denied").as_str())
    );
    assert_saved_show_on_screen(&app);
}

#[test]
fn kept_changes_that_cannot_be_read_are_not_asked_for_by_the_show_on_screen() {
    let mut read = found(Some(STORM), Some(SHOW), None);
    read.kept = Err("permission denied".to_owned());
    // The show on screen brings back its own changes, so that the kept ones
    // are not needed and their failure is not told
    let app = renamed(storm(), "Newer").opened(read);
    let name = app.workspace.cue(CueId(1)).map(|cue| cue.name.as_str());
    assert_eq!(name, Some("Newer"));
    assert_eq!(app.problems.file, None);
}

#[test]
fn the_failure_to_bring_back_goes_when_another_show_opens() {
    let mut read = found(Some(STORM), Some(SHOW), None);
    read.kept = Err("permission denied".to_owned());
    let app = App::default().opened(read);
    assert!(app.problems.file.is_some());
    let opened = app.opened(found(Some(CALM), Some(SHOW), None));
    assert_eq!(opened.problems.file, None);
}

#[test]
fn kept_changes_equal_to_the_saved_show_come_back_silently_without_a_change_to_undo() {
    let app = App::default().opened(found(Some(STORM), Some(SHOW), Some(SHOW)));
    assert_eq!(app.problems.file, None);
    assert_eq!(app.notices.told, None);
    assert_saved_show_on_screen(&app);
    let undone = app.send(Command::Undo);
    assert_saved_show_on_screen(&undone);
}

/// Returns the show that opens from a show file and the kept file that
/// `prepare` makes, read through a keeper as opening reads them
fn opened_from_disk(prepare: impl FnOnce(&Path)) -> App {
    let directory = temporary();
    let file = directory.path().join("storm.cinq.toml");
    let unsaved_directory = directory.path().join("unsaved");
    write(&file, SHOW, true).expect("the show can be written");
    prepare(&kept_file(&unsaved_directory, Some(&file)));
    let keeper = Keeper::new(Some(unsaved_directory));
    let read = Read::new(Some(file), keeper.reader().as_ref());
    App::default().opened(read)
}

fn kept_in(file: &Path, bytes: &[u8]) {
    fs::create_dir_all(file.parent().expect("a kept file has a directory"))
        .expect("the directory can be made");
    fs::write(file, bytes).expect("the kept file can be written");
}

#[test]
fn kept_file_cut_off_in_a_character_is_told_and_the_saved_show_opens() {
    // A crash can leave the file ending halfway through a character
    let app = opened_from_disk(|kept| kept_in(kept, &[b'a', 0xC3]));
    assert!(note(&app).starts_with(BRING_BACK), "{}", note(&app));
    assert!(note(&app).contains("UTF-8"), "{}", note(&app));
    assert_saved_show_on_screen(&app);
}

#[cfg(unix)]
#[test]
fn directory_in_place_of_a_kept_file_is_told_by_why_and_the_saved_show_opens() {
    let app = opened_from_disk(|kept| {
        fs::create_dir_all(kept).expect("the directory can be made");
    });
    assert_eq!(
        app.problems.file.as_deref(),
        Some(format!("{BRING_BACK}is a directory").as_str())
    );
    assert_saved_show_on_screen(&app);
}

#[test]
fn kept_file_that_is_a_show_comes_back_as_one_change_through_the_keeper() {
    let kept = SHOW.replace("Note", "Changed");
    let app = opened_from_disk(|file| kept_in(file, kept.as_bytes()));
    assert_eq!(app.problems.file, None);
    assert!(app.show.unsaved());
}
