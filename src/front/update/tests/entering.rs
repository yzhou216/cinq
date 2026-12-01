// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns the state after the messages, which a test sends one at a time
pub(in crate::front::update) fn after(
    app: App,
    messages: impl IntoIterator<Item = Message>,
) -> App {
    messages
        .into_iter()
        .fold(app, |app, message| app.next(message).0)
}

/// Types the keys one after another, as the window delivers them, and returns
/// the state with the task that the last key started.  The keys are written as
/// the configuration file writes a sequence, apart by spaces, as in `3 o` or
/// `Control+r`.
pub(in crate::front::update) fn typing_task(app: App, keys: &str) -> (App, Task<Message>) {
    sequence(keys)
        .expect("keys in the tests are valid")
        .into_iter()
        .fold((app, Task::none()), |(app, _), press| {
            app.typed(press, false)
        })
}

/// Returns the state after `text` goes into a field a key at a time, as the
/// widget reports it: each prefix of it as `message` makes it, with the
/// keyboard still in the field
pub(in crate::front::update) fn typed_into(
    app: App,
    text: &str,
    message: impl Fn(String) -> Message,
) -> App {
    text.char_indices().fold(app, |app, (at, key)| {
        let prefix = text[..at + key.len_utf8()].to_owned();
        after(
            app,
            [
                message(prefix),
                Message::Report(Report::Held(Held {
                    any: true,
                    ..Held::default()
                })),
            ],
        )
    })
}

pub(in crate::front::update) fn typed_setting(app: App, setting: Setting, text: &str) -> App {
    after(app, [Message::SettingTyped(setting, text.to_owned())])
}

pub(in crate::front::update) fn typing(app: App, keys: &str) -> App {
    typing_task(app, keys).0
}

/// Returns the keys that act in text fields, apart from those of GO and
/// Panic: those that open and save shows, go back and forward, and move
/// between fields
pub(in crate::front::update) fn field_keys() -> [Press; 7] {
    let tab = || Key::Named(Named::Tab);
    let control = |key: &str| chord(Key::Character(key.into()), Modifiers::CTRL);
    [
        control("l"),
        control("s"),
        control("S"),
        control("o"),
        control("i"),
        press(tab()),
        chord(tab(), Modifiers::SHIFT),
    ]
}
