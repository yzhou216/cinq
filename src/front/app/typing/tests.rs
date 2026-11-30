// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::keyboard::{Key, Modifiers};

use super::Typing;
use crate::{
    back::OutputId,
    front::{keymap::Press, message::Setting},
};

fn halfway() -> Typing {
    let press = Press::from_key(&Key::Character("d".into()), Modifiers::empty());
    Typing::default()
        .with_keys(press.into_iter().collect())
        .with_typed(Some((Setting::NewCues(OutputId(1)), "-".to_owned())))
}

#[test]
fn keys_wait_only_through_a_message_that_lets_them() {
    assert_eq!(halfway().lingering(true, true).keys().len(), 1);
    assert!(halfway().lingering(false, true).keys().is_empty());
}

#[test]
fn the_text_of_a_setting_lives_only_through_a_message_that_keeps_it() {
    assert!(halfway().lingering(true, true).typed().is_some());
    assert!(halfway().lingering(true, false).typed().is_none());
}

#[test]
fn only_the_text_of_a_field_that_waits_is_forgotten_once_it_applies() {
    let waiting = Setting::NewCues(OutputId(1));
    let eager = Setting::OutputName(OutputId(1));
    assert!(waiting.waits() && !eager.waits());
    let settled = |setting| {
        Typing::default()
            .with_typed(Some((setting, "x".to_owned())))
            .unwaiting()
    };
    assert!(settled(waiting).typed().is_none());
    assert!(settled(eager).typed().is_some());
}
