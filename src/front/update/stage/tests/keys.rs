// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::keyboard::{Key, key::Named};

use super::{focusing, opened};
use crate::{
    back::CueId,
    front::{
        App, Caret, Direction, Focus,
        update::tests::{field_keys, press},
    },
};

#[test]
fn no_field_takes_the_keyboard_while_the_stage_window_has_it() {
    let open = opened();
    let selected = App {
        navigation: open.navigation.with_selected(Some(CueId(1))),
        ..open
    };
    let staged = focusing(selected, true);
    let (staged, naming) = staged.focused(Focus::Name(Caret::End));
    let (staged, next) = staged.focused(Focus::Next);
    let (staged, previous) = staged.focused(Focus::Previous);
    assert_eq!((naming.units(), next.units(), previous.units()), (0, 0, 0));
    let (_, naming) = focusing(staged, false).focused(Focus::Name(Caret::End));
    assert_eq!(naming.units(), 1);
}

#[test]
fn key_of_fullscreen_held_down_toggles_the_stage_window_once() {
    let f11 = press(Key::Named(Named::F11));
    let (open, toggling) = opened().typed(f11, false);
    assert_eq!(toggling.units(), 1);
    let (_, repeating) = open.typed(f11, true);
    assert_eq!(repeating.units(), 0);
}

#[test]
fn help_key_opens_the_page_from_the_main_window_only() {
    // The page opens in the main window, which the fullscreen stage window
    // may cover
    let typed = |in_stage: bool| {
        let (next, task) = focusing(opened(), in_stage).typed(press(Key::Named(Named::F1)), false);
        (next.typing.help(), task.units())
    };
    assert_eq!(typed(false), (true, 0));
    assert_eq!(typed(true), (false, 0));
}

#[test]
fn other_help_page_keys_act_from_the_stage_window_so_that_it_closes() {
    // The view hides the main window under the page, so that no field of
    // it takes the keys, and the update only decides which keys act
    let open = opened();
    let keyboard = focusing(open.typing_changed(|typing| typing.with_help(true)), true);
    let keys = [
        press(Key::Named(Named::F1)),
        press(Key::Character("j".into())),
    ]
    .into_iter()
    .chain(field_keys())
    .chain([press(Key::Character("q".into()))]);
    let typed = keys
        .scan(keyboard, |app, key| {
            let (next, task) = std::mem::take(app).typed(key, false);
            let outcome = (next.typing.help(), task.units());
            *app = next;
            Some(outcome)
        })
        .collect::<Vec<_>>();
    // Help does nothing, scrolling takes a task, the keys that move between
    // fields, open and save shows, or go back and forward take none, and the
    // key of closing closes
    let expected = [
        (true, 0),
        (true, 1),
        (true, 0),
        (true, 0),
        (true, 0),
        (true, 0),
        (true, 0),
        (true, 0),
        (true, 0),
        (false, 0),
    ];
    assert_eq!(typed, expected);
}

#[test]
fn keys_of_search_help_and_hints_answer_from_the_stage_window_that_the_main_window_takes_them() {
    let typed = |key: Key, in_stage: bool| {
        focusing(opened(), in_stage)
            .typed(press(key), false)
            .0
            .notices
            .remark
    };
    let words = Some("Click the main window for search, help, or hint mode");
    assert_eq!(typed(Key::Named(Named::F1), true), words);
    assert_eq!(typed(Key::Character("f".into()), true), words);
    assert_eq!(typed(Key::Named(Named::F1), false), None);
    let (searched, _) = focusing(opened(), true).searching(Direction::Forward);
    assert_eq!(searched.notices.remark, words);
}

#[test]
fn stage_window_taking_the_keyboard_leaves_hint_mode() {
    let hinting = || opened().hinting().0;
    assert!(hinting().typing.hints().is_some());
    assert!(focusing(hinting(), true).typing.hints().is_none());
    assert!(focusing(hinting(), false).typing.hints().is_some());
}
