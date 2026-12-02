// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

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

#[test]
fn failed_save_of_a_show_that_went_does_not_blame_the_show_on_screen() {
    let changed = renamed(storm(), "Cue");
    let failed = Saved {
        result: Err("disk full".to_owned()),
        ..saving(&changed, STORM)
    };
    let calm = changed.opened(found(Some(CALM), Some(SHOW), None));
    let after = calm.saved(failed);
    let told = after.notices.told.as_deref().unwrap_or_default();
    assert!(!told.starts_with("Cannot save"), "{told}");
    assert_eq!(after.problems.file, None);
}
