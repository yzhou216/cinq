// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn locked(app: App) -> App {
    app.send(Command::ShowMode(true))
}

#[test]
#[ignore = "opening a show silently turns show mode off"]
fn opening_another_show_keeps_show_mode_on() {
    let app = locked(storm()).opened(found(Some(CALM), Some(SHOW), None));
    assert!(app.workspace.show_mode());
}

#[test]
fn kept_changes_come_back_in_a_show_opened_from_show_mode() {
    let kept = SHOW.replace("Note", "Changed");
    let app = locked(storm()).opened(found(Some(CALM), Some(SHOW), Some(&kept)));
    let name = app.workspace.cue(CueId(1)).map(|cue| cue.name.as_str());
    assert_eq!(name, Some("Changed"));
}
