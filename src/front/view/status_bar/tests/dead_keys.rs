// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{added, has_hint, hinted, keyed, opened};
use crate::front::{App, update::Show};

/// Returns the state with a show that has a file and unsaved changes, whose
/// latest change is an added cue
fn unsaved(app: App) -> App {
    let workspace = added();
    App {
        show: Show::in_file("/shows/a.cinq.toml").revised_by(&workspace),
        workspace,
        ..app
    }
}

#[test]
fn the_bar_hints_the_key_of_save_and_of_undo_while_the_cue_list_has_the_keys() {
    let app = unsaved(opened(false, false));
    assert!(has_hint(&app, "Control+s: save"));
    assert!(
        hinted(&app)
            .iter()
            .any(|(_, hint)| hint.contains("u: undo"))
    );
}

#[test]
fn an_open_menu_hints_no_key_of_save() {
    let app = keyed(unsaved(opened(false, false)), |keyboard| {
        keyboard.with_menu(true)
    });
    assert!(!has_hint(&app, "Control+s: save"));
}

#[test]
fn the_help_page_hints_no_key_of_save() {
    assert!(!has_hint(&unsaved(opened(false, true)), "Control+s: save"));
}

#[test]
fn the_help_page_hints_no_key_of_undo() {
    let app = unsaved(opened(false, true));
    assert!(
        hinted(&app)
            .iter()
            .all(|(_, hint)| !hint.contains("u: undo"))
    );
}
