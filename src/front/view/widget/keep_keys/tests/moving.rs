// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{Element, widget::Row};

use super::*;

/// Gives the keyboard to the field at a place in the order of the window and
/// takes it from the rest, as the move of the update does
struct Nth {
    at: usize,
    visited: usize,
}

impl Operation for Nth {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.visited == self.at {
            state.focus();
        } else {
            state.unfocus();
        }
        self.visited += 1;
    }
}

/// Returns a text field that has the keyboard, then a closed list, both of
/// which let every key through
fn text_then_list() -> (Probe, Probe) {
    (
        Probe::field(true, lets_through),
        Probe::list(false, lets_through),
    )
}

#[test]
fn keys_follow_the_field_that_has_the_keyboard_from_text_to_list_and_off_the_fields() {
    let keymap = Keymap::default();
    let (text, list) = text_then_list();
    let mut rig = Rig::new(keep_keys(
        Row::with_children([Element::from(text), Element::from(list)]),
        &keymap,
    ));
    let undo = press(letter("u"), Modifiers::empty());
    let escape = press(named(Named::Escape), Modifiers::empty());
    let space = press(named(Named::Space), Modifiers::empty());
    // Undo is a key of the list alone, and Escape and Space act in all
    let stops = [(0, kept()), (1, passes()), (0, kept()), (2, passes())];
    stops.into_iter().for_each(|(at, undone)| {
        rig.operate(&mut Nth { at, visited: 0 });
        assert_eq!(outcome(&rig.send(&undo)), undone, "field {at}");
        assert_eq!(outcome(&rig.send(&escape)), passes(), "field {at}");
        assert_eq!(outcome(&rig.send(&space)), passes(), "field {at}");
    });
}

#[test]
fn keys_that_delete_reach_the_text_field_only_while_it_has_the_keyboard() {
    let keymap = Keymap::default();
    let (text, list) = text_then_list();
    let (in_text, in_list) = (text.seen(), list.seen());
    let mut rig = Rig::new(keep_keys(
        Row::with_children([Element::from(text), Element::from(list)]),
        &keymap,
    ));
    let delete = press(letter("w"), Modifiers::CTRL);
    rig.send(&delete);
    // Both fields of the row see the three events that the key is rewritten
    // into, and not the key
    assert_eq!((in_text.borrow().len(), in_list.borrow().len()), (3, 3));
    rig.operate(&mut Nth { at: 1, visited: 0 });
    rig.send(&delete);
    assert_eq!((in_text.borrow().len(), in_list.borrow().len()), (4, 4));
    assert!(in_list.borrow().contains(&delete));
}

#[test]
fn enter_leaves_whichever_field_has_the_keyboard_once_it_has_it() {
    let keymap = Keymap::default();
    let (text, list) = text_then_list();
    let mut rig = Rig::new(keep_keys(
        Row::with_children([Element::from(text), Element::from(list)]),
        &keymap,
    ));
    let enter = press(named(Named::Enter), Modifiers::empty());
    let leaves = (true, vec![Sent::Cues]);
    [(1, leaves), (2, passes()), (0, (true, vec![Sent::Cues]))]
        .into_iter()
        .for_each(|(at, outcome_of_enter)| {
            rig.operate(&mut Nth { at, visited: 0 });
            assert_eq!(outcome(&rig.send(&enter)), outcome_of_enter, "field {at}");
        });
}
