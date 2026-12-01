// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{
    Event,
    keyboard::{Key, Modifiers, key::Named},
};

use super::*;
use crate::front::{
    message::LineKey,
    view::widget::probe::{Probe, Rig, key_press},
};

fn arrow(named: Named) -> Event {
    key_press(Key::Named(named), Modifiers::empty(), None, false)
}

/// Sends `event` to a focused field in the region, which tells the keys the
/// field saw and what the region did
fn sent(event: &Event) -> (Vec<Message>, bool, usize) {
    let field = Probe::field(true, |_| false);
    let seen = field.seen();
    let run = Rig::new(line_keys(field)).send(event);
    (run.messages, run.captured, seen.borrow().len())
}

#[test]
fn arrow_up_recalls_an_older_search_and_the_field_never_sees_it() {
    let (messages, captured, seen) = sent(&arrow(Named::ArrowUp));
    assert!(matches!(
        messages.as_slice(),
        [Message::SearchKey(LineKey::Older)]
    ));
    assert!(captured);
    assert_eq!(seen, 0);
}

#[test]
fn arrow_down_recalls_a_newer_search_and_the_field_never_sees_it() {
    let (messages, captured, seen) = sent(&arrow(Named::ArrowDown));
    assert!(matches!(
        messages.as_slice(),
        [Message::SearchKey(LineKey::Newer)]
    ));
    assert!(captured);
    assert_eq!(seen, 0);
}

#[test]
fn other_keys_go_to_the_field_untouched() {
    let (messages, captured, seen) = sent(&arrow(Named::ArrowLeft));
    assert!(messages.is_empty());
    assert!(!captured);
    assert_eq!(seen, 1);
}
