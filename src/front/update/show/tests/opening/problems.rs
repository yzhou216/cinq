// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn file_that_is_not_a_show_leaves_the_show_on_screen() {
    let app = storm().opened(found(Some("/shows/broken.cinq.toml"), Some("[[list"), None));
    assert_eq!(app.show.name(), "storm.cinq.toml");
    assert!(app.problems.file.is_some());
}

#[test]
fn file_that_is_not_a_show_is_told_by_its_name_and_where_it_goes_wrong_in_one_line() {
    let text = "[[list]]\nname = \"Main\"\n[[list.cue]]\nname = \"Knock\nid = 1\n";
    let app = App::default().opened(found(Some("/shows/big.cinq.toml"), Some(text), None));
    assert!(app.problems.open_failed);
    let problem = app.problems.file.as_deref().unwrap_or_default();
    assert!(
        problem.starts_with("Cannot open big.cinq.toml: line 4, column 14: "),
        "{problem}"
    );
    assert_eq!(problem.lines().count(), 1, "{problem}");
    let opened = app.opened(found(Some(STORM), Some(SHOW), None));
    assert!(!opened.problems.open_failed && opened.problems.file.is_none());
}

#[test]
fn file_with_a_key_that_is_not_known_is_told_by_the_key_in_one_short_line() {
    let text = "[[list]]\nname = \"Main\"\n[[list.cue]]\nid = 1\nlevl = -10.0\n";
    let app = storm().opened(found(Some("/shows/typo.cinq.toml"), Some(text), None));
    assert!(app.problems.open_failed);
    assert_eq!(app.show.name(), "storm.cinq.toml");
    assert_eq!(
        app.problems.file.as_deref(),
        Some("Cannot open typo.cinq.toml: line 5, column 1: unknown field `levl`")
    );
}

#[test]
fn failure_to_keep_outlasts_a_problem_of_opening_until_a_show_opens_or_saves() {
    let failed = || {
        storm().with_keep_problem(Some(Keeping::Failed(
            "Cannot keep the unsaved changes".to_owned(),
        )))
    };
    let broken = found(Some("/shows/broken.cinq.toml"), Some("[[list"), None);
    let app = failed().opened(broken);
    assert!(app.problems.file.is_some() && app.problems.keep.is_some());
    let opened = app.opened(found(Some(CALM), Some(SHOW), None));
    assert!(opened.problems.file.is_none() && opened.problems.keep.is_none());
    let app = failed();
    let save = saving(&app, STORM);
    assert!(app.saved(save).problems.keep.is_none());
}

#[test]
fn failure_to_keep_takes_back_the_note_that_changes_were_kept() {
    let app = renamed(storm(), "Cue").opened(found(Some(CALM), Some(SHOW), None));
    assert!(app.notices.told.is_some());
    assert!(app.with_keep_problem(None).notices.told.is_some());
    let app = renamed(storm(), "Cue").opened(found(Some(CALM), Some(SHOW), None));
    assert_eq!(
        app.with_keep_problem(Some(Keeping::Failed("late".to_owned())))
            .notices
            .told,
        None
    );
}

#[test]
fn directory_in_place_of_a_show_is_told_without_an_error_number() {
    // Path of its own, since that of temp_dir on Windows ends in a separator,
    // which makes it read as missing
    let directory = tempfile::tempdir().unwrap();
    let reason = crate::front::files::read(directory.path()).expect_err("a directory is no show");
    assert!(!reason.is_empty(), "the reason says something");
    assert!(!reason.contains("os error"), "{reason}");
}
