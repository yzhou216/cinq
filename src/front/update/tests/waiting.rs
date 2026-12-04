// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::cue_count;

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

#[test]
fn a_turn_of_the_wheel_drops_the_keys_typed_halfway() {
    let waiting = delivered(show(Some(CueId(4))), "2 d");
    assert_eq!(waiting.typing.keys().len(), 2);
    let wheeled = after(waiting, [Message::Wheeled]);
    assert!(wheeled.typing.keys().is_empty());
    assert_eq!(cue_count(&delivered(wheeled, "d").workspace), 12);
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
    assert_eq!(cue_count(&delivered(clicked, "d").workspace), 12);
}

/// Returns the state after `message` finds the keys `2 d` typed halfway, in a
/// window that `message` may name
fn halfway(message: impl FnOnce(window::Id) -> Message) -> App {
    let (app, main) = windowed(show(Some(CueId(4))));
    let waiting = delivered(app, "2 d");
    assert_eq!(waiting.typing.keys().len(), 2);
    after(waiting, [message(main)])
}

/// Returns the state after `message` finds the text of the level field of
/// cue 4 typed, in a window that `message` may name.  Typing in a field drops
/// keys typed halfway, so the two are set up apart.
fn in_field(message: impl FnOnce(window::Id) -> Message) -> App {
    let (app, main) = windowed(show(Some(CueId(4))));
    let typed = typed_setting(app, Setting::Level(CueId(4)), "-2");
    assert!(typed.typing.typed().is_some());
    after(typed, [message(main)])
}

#[test]
fn a_report_keeps_the_keys_typed_halfway_and_the_text_of_a_field() {
    let report = || Message::Report(Report::Recheck);
    assert_eq!(halfway(|_| report()).typing.keys().len(), 2);
    assert!(in_field(|_| report()).typing.typed().is_some());
}

#[test]
fn a_new_configuration_or_a_window_taking_the_keyboard_drops_the_keys_but_not_the_text() {
    let configured = || Message::Report(Report::Reconfigured(Box::default()));
    let focused = Message::Report;
    assert!(halfway(|_| configured()).typing.keys().is_empty());
    assert!(
        halfway(|main| focused(Report::WindowFocused(main)))
            .typing
            .keys()
            .is_empty()
    );
    assert!(in_field(|_| configured()).typing.typed().is_some());
    assert!(
        in_field(|main| focused(Report::WindowFocused(main)))
            .typing
            .typed()
            .is_some()
    );
}
