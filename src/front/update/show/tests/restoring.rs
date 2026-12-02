// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod disk;
mod new_show;

use super::*;

const BRING_BACK: &str = "Cannot bring back the unsaved changes to storm.cinq.toml: ";

/// Show file with a key that no show has
const MISTYPED: &str = "[[list]]\nname = \"Main\"\n[[list.cue]]\nid = 1\nlevl = -10.0\n";

fn note(app: &App) -> &str {
    app.problems.file.as_deref().unwrap_or_default()
}

/// Checks that the note is the failure to bring back changes, ending as given
fn assert_told(app: &App, rest: &str) {
    assert_eq!(note(app), format!("{BRING_BACK}{rest}"));
}

/// Returns what opening reads when the kept changes cannot be read
fn unreadable() -> Read {
    Read {
        kept: Err("permission denied".to_owned()),
        ..found(Some(STORM), Some(SHOW), None)
    }
}

fn cue_name(app: &App) -> Option<&str> {
    app.workspace.cue(CueId(1)).map(|cue| cue.name.as_str())
}

/// Checks that the show on screen is the saved one and that opening it did
/// not fail
fn assert_saved_show_on_screen(app: &App) {
    assert_eq!(cue_name(app), Some("Note"));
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
    assert_told(&app, "line 5, column 1: unknown field `levl`");
    assert_saved_show_on_screen(&app);
}

#[test]
fn kept_changes_that_cannot_be_read_are_told_by_why_and_the_saved_show_opens() {
    let app = App::default().opened(unreadable());
    assert_told(&app, "permission denied");
    assert_saved_show_on_screen(&app);
}

#[test]
fn kept_changes_that_cannot_be_read_are_not_asked_for_by_the_show_on_screen() {
    // The show on screen brings back its own changes, so that the kept ones
    // are not needed and their failure is not told
    let app = renamed(storm(), "Newer").opened(unreadable());
    assert_eq!(cue_name(&app), Some("Newer"));
    assert_eq!(app.problems.file, None);
}

#[test]
fn the_failure_to_bring_back_goes_when_another_show_opens() {
    let app = App::default().opened(unreadable());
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
