// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{
    Element, Point,
    advanced::widget::{Id, Operation, operation::focusable},
    widget::{button, checkbox},
};

use super::*;
use crate::front::view::widget::probe::{Rig, Run};

/// Reads the widgets that an operation finds focusable, by identity and
/// whether each has the keyboard
#[derive(Default)]
struct Reading(Vec<(Option<Id>, bool)>);

impl Operation for Reading {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.0.push((id.cloned(), state.is_focused()));
    }
}

fn reading(rig: &mut Rig<'_>) -> Vec<(Option<Id>, bool)> {
    let mut found = Reading::default();
    rig.operate(&mut found);
    found.0
}

fn bare_check<'a>() -> Element<'a, Message> {
    checkbox(false)
        .label("Loop")
        .on_toggle(|_| Message::Back(1))
        .into()
}

fn bare_button<'a>() -> Element<'a, Message> {
    button("Go").on_press(Message::Back(2)).into()
}

fn check_rig(keymap: &Keymap, flip: Option<Message>, leaves: bool) -> Rig<'_> {
    Rig::new(Element::new(Focused::check(
        bare_check(),
        flip,
        leaves,
        keymap,
    )))
}

fn button_rig(keymap: &Keymap, leaves: bool) -> Rig<'_> {
    Rig::new(Element::new(Focused::button(
        bare_button(),
        act(),
        leaves,
        keymap,
    )))
}

fn sent(run: &Run) -> (bool, usize) {
    (run.captured, run.messages.len())
}

#[test]
fn a_check_that_can_change_takes_part_in_operations_and_one_that_cannot_stays_out() {
    let keymap = Keymap::default();
    let mut changes = check_rig(&keymap, Some(act()), false);
    assert_eq!(reading(&mut changes), [(Some(Id::new("check")), false)]);
    let mut fixed = check_rig(&keymap, None, false);
    assert_eq!(reading(&mut fixed), []);
    // With nothing to focus, a move of the keyboard finds no widget, so that
    // Enter is left alone
    fixed.operate(&mut focusable::focus(Id::new("check")));
    assert_eq!(sent(&fixed.send(&key_event(enter(), false))), (false, 0));
}

#[test]
fn a_button_takes_part_in_operations_under_its_own_identity() {
    let keymap = Keymap::default();
    let mut rig = button_rig(&keymap, false);
    assert_eq!(reading(&mut rig), [(Some(Id::new("button")), false)]);
}

#[test]
fn the_keyboard_moves_to_the_widget_and_away_with_the_operations_of_the_fields() {
    let keymap = Keymap::default();
    let mut rig = check_rig(&keymap, Some(act()), false);
    rig.operate(&mut focusable::focus(Id::new("check")));
    assert_eq!(reading(&mut rig), [(Some(Id::new("check")), true)]);
    rig.operate(&mut focusable::unfocus());
    assert_eq!(reading(&mut rig), [(Some(Id::new("check")), false)]);
    // The keyboard of another field takes it from the widget
    rig.operate(&mut focusable::focus(Id::new("check")));
    rig.operate(&mut focusable::focus(Id::new("name")));
    assert_eq!(reading(&mut rig), [(Some(Id::new("check")), false)]);
}

#[test]
fn enter_acts_once_in_the_widget_only_after_the_keyboard_moved_to_it() {
    let keymap = Keymap::default();
    let mut rig = check_rig(&keymap, Some(act()), true);
    let at = |repeat| key_event(enter(), repeat);
    assert_eq!(sent(&rig.send(&at(false))), (false, 0));
    rig.operate(&mut focusable::focus(Id::new("check")));
    // It acts and leaves for the cue list, once however long it is held
    let run = rig.send(&at(false));
    assert!(matches!(
        run.messages.as_slice(),
        [Message::Edit(..), Message::Focus(Focus::Cues)]
    ));
    assert!(run.captured);
    assert_eq!(sent(&rig.send(&at(true))), (true, 0));
}

#[test]
fn a_button_presses_with_enter_and_stays_when_it_does_not_leave() {
    let keymap = Keymap::default();
    let mut rig = button_rig(&keymap, false);
    rig.operate(&mut focusable::focus(Id::new("button")));
    let run = rig.send(&key_event(enter(), false));
    assert!(matches!(run.messages.as_slice(), [Message::Edit(..)]));
    assert!(run.captured);
}

#[test]
fn space_and_escape_stay_go_and_panic_in_a_widget_that_has_the_keyboard() {
    let keymap = Keymap::default();
    let mut rig = check_rig(&keymap, Some(act()), true);
    rig.operate(&mut focusable::focus(Id::new("check")));
    [Named::Space, Named::Escape, Named::Tab, Named::ArrowDown]
        .map(Key::Named)
        .into_iter()
        .for_each(|key| {
            assert_eq!(sent(&rig.send(&key_event(key.clone(), false))), (false, 0));
            assert_eq!(sent(&rig.send(&key_event(key, true))), (false, 0));
        });
}

#[test]
fn a_click_takes_the_keyboard_and_reaches_the_look_of_the_widget() {
    let keymap = Keymap::default();
    let mut rig = check_rig(&keymap, Some(act()), false);
    rig.operate(&mut focusable::focus(Id::new("check")));
    let click = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let run = rig.send_at(&click, mouse::Cursor::Available(Point::new(2.0, 2.0)));
    assert!(matches!(run.messages.as_slice(), [Message::Back(1)]));
    assert_eq!(reading(&mut rig), [(Some(Id::new("check")), false)]);
}

#[test]
fn the_widget_keeps_room_after_a_checkbox_and_none_after_a_button() {
    let keymap = Keymap::default();
    let width = |element| Rig::new(element).bounds().width;
    assert!(check_rig(&keymap, Some(act()), false).bounds().width > width(bare_check()));
    assert_eq!(
        button_rig(&keymap, false).bounds().width,
        width(bare_button())
    );
}

#[test]
fn the_widget_draws_with_and_without_the_keyboard_and_shows_a_pointer_over_a_button() {
    let keymap = Keymap::default();
    let mut rig = button_rig(&keymap, false);
    rig.draw();
    rig.operate(&mut focusable::focus(Id::new("button")));
    rig.draw();
    let over = mouse::Cursor::Available(Point::new(2.0, 2.0));
    assert_eq!(rig.interaction(over), mouse::Interaction::Pointer);
    assert_ne!(
        rig.interaction(mouse::Cursor::Unavailable),
        mouse::Interaction::Pointer
    );
}
