// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Types the keys through [`App::next`], as the window delivers them, which
/// keeps what that does to a sequence typed halfway
fn delivered(app: App, keys: &str) -> App {
    after(
        app,
        sequence(keys)
            .expect("keys in the tests are valid")
            .into_iter()
            .map(|press| Message::Typed {
                press,
                repeat: false,
            }),
    )
}

fn cues(app: &App) -> usize {
    app.workspace.lists()[0].cues.len()
}

#[test]
fn a_turn_of_the_wheel_drops_the_keys_typed_halfway() {
    let waiting = delivered(show(Some(CueId(4))), "2 d");
    assert_eq!(waiting.typing.keys().len(), 2);
    let wheeled = after(waiting, [Message::Wheeled]);
    assert!(wheeled.typing.keys().is_empty());
    assert_eq!(cues(&delivered(wheeled, "d")), 12);
}

#[test]
fn keys_that_only_scroll_keep_the_hint_to_paste() {
    let copied = || delivered(show(Some(CueId(4))), "y y");
    assert!(on_clipboard(&copied()).is_some());
    ["Control+e", "Control+y", "z z", "z t", "z b"]
        .into_iter()
        .for_each(|keys| {
            let after = delivered(copied(), keys);
            assert!(on_clipboard(&after).is_some(), "{keys}");
        });
}

#[test]
fn a_click_drops_the_keys_typed_halfway() {
    let waiting = delivered(show(Some(CueId(4))), "d");
    let clicked = after(waiting, [Message::Clicked]);
    assert!(clicked.typing.keys().is_empty());
    assert_eq!(cues(&delivered(clicked, "d")), 12);
}
