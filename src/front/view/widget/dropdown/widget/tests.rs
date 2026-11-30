// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod changing;
mod parts;

use iced::{
    Point, Rectangle,
    advanced::{clipboard, widget::operation::Focusable},
    keyboard::Modifiers,
};

use super::*;
use crate::front::{
    keymap::{Keymap, desk},
    view::widget::{
        dropdown::{
            dropdown,
            testing::{OPTIONS, Sent, click, key_with, redrawn, sent, tap},
        },
        probe::renderer,
    },
};

fn list(keymap: &Keymap) -> Dropdown<'_> {
    dropdown(OPTIONS, Some(OPTIONS[0]), Message::Step, keymap)
}

fn enter() -> Key {
    Key::Named(Named::Enter)
}

fn letter(text: &str) -> Key {
    Key::Character(text.into())
}

fn over() -> mouse::Cursor {
    mouse::Cursor::Available(Point::new(10.0, 10.0))
}

fn away() -> mouse::Cursor {
    mouse::Cursor::Available(Point::new(500.0, 500.0))
}

/// A list laid out at the origin with the state that iced keeps for it
struct Rig {
    tree: Tree,
    renderer: Renderer,
    node: layout::Node,
}

impl Rig {
    fn new(list: &Dropdown<'_>) -> Self {
        Self {
            tree: Tree::new(list as &dyn Widget<Message, Theme, Renderer>),
            renderer: renderer(),
            node: layout::Node::new(Size::new(100.0, 30.0)),
        }
    }

    fn send(&mut self, list: &mut Dropdown<'_>, cursor: mouse::Cursor, event: &Event) -> Sent {
        let Self {
            tree,
            renderer,
            node,
        } = self;
        sent(|shell| {
            list.update(
                tree,
                event,
                Layout::new(node),
                cursor,
                renderer,
                &mut clipboard::Null,
                shell,
                &Rectangle::with_size(Size::new(1000.0, 1000.0)),
            );
        })
    }

    fn state(&mut self) -> &mut State {
        self.tree.state.downcast_mut::<State>()
    }

    fn is_open(&mut self) -> bool {
        self.state().shared.is_open()
    }
}

#[test]
fn a_click_on_the_list_opens_its_menu_and_a_click_beside_it_does_nothing() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    let beside = rig.send(&mut list, away(), &click());
    assert!(beside.messages.is_empty());
    assert!(!beside.captured);
    assert!(!rig.is_open());
    let on = rig.send(&mut list, over(), &click());
    assert_eq!(on.opens(), [true]);
    assert!(on.captured);
    assert!(rig.is_open());
}

#[test]
fn a_list_without_options_opens_no_menu_but_still_asks_for_options() {
    let keymap = Keymap::default();
    let mut list =
        dropdown(Vec::<isize>::new(), None, Message::Step, &keymap).on_open(Message::Clicked);
    let mut rig = Rig::new(&list);
    let on = rig.send(&mut list, over(), &click());
    assert!(matches!(on.messages[..], [Message::Clicked]));
    assert!(on.captured);
    assert!(!rig.is_open());
}

#[test]
fn enter_opens_the_menu_only_while_the_list_has_the_keyboard() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    let without = rig.send(&mut list, away(), &tap(enter()));
    assert!(without.messages.is_empty());
    assert!(!without.captured);
    assert!(!rig.is_open());
    rig.state().focused = true;
    let with = rig.send(&mut list, away(), &tap(enter()));
    assert_eq!(with.opens(), [true]);
    assert!(with.captured);
    assert!(rig.is_open());
    assert!(!rig.state().focused, "the menu has the keyboard now");
}

#[test]
fn enter_bound_to_go_goes_on_to_act_instead_of_opening_the_menu() {
    let keymap = desk("go = \"Enter\"\nstandby = []\nrow_to_top = []");
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.state().focused = true;
    let go = rig.send(&mut list, away(), &tap(enter()));
    assert!(go.messages.is_empty());
    assert!(!go.captured);
    assert!(!rig.is_open());
}

#[test]
fn a_click_takes_the_keyboard_away_from_the_list() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.state().focused = true;
    rig.send(&mut list, away(), &click());
    assert!(!rig.state().focused);
    assert!(!rig.is_open());
}

#[test]
fn an_open_menu_takes_the_keys_of_the_rest_of_the_batch_that_opened_it() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.send(&mut list, over(), &click());
    let down = rig.send(&mut list, away(), &tap(letter("j")));
    assert!(down.captured, "the highlight moves");
    assert!(rig.is_open());
    let pick = rig.send(&mut list, away(), &tap(enter()));
    assert_eq!(pick.steps(), [OPTIONS[1]]);
    assert_eq!(pick.opens(), [false]);
    assert!(pick.captured);
    assert!(!rig.is_open());
}

#[test]
fn escape_and_space_close_the_menu_and_still_reach_what_they_act_on() {
    let keymap = Keymap::default();
    [Named::Escape, Named::Space].into_iter().for_each(|key| {
        let mut list = list(&keymap);
        let mut rig = Rig::new(&list);
        rig.send(&mut list, over(), &click());
        // A motion typed halfway does not make the key wait
        rig.send(&mut list, away(), &tap(letter("g")));
        let closing = rig.send(&mut list, away(), &tap(Key::Named(key)));
        assert_eq!(closing.opens(), [false], "{key:?}");
        assert!(closing.steps().is_empty(), "{key:?}");
        assert!(!closing.captured, "{key:?}");
        assert!(!rig.is_open(), "{key:?}");
        assert!(!rig.state().is_focused(), "{key:?} leaves the list");
    });
}

#[test]
fn a_close_by_key_hands_the_keyboard_back_so_that_enter_opens_the_menu_again() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.send(&mut list, over(), &click());
    let close = rig.send(&mut list, away(), &key_of("e", Modifiers::CTRL));
    assert!(close.captured);
    assert!(!rig.is_open());
    assert!(rig.state().is_focused(), "at once, as a question finds it");
    assert!(
        !rig.state().focused,
        "the list takes it with the next event"
    );
    rig.send(&mut list, away(), &redrawn());
    assert!(rig.state().focused);
    let again = rig.send(&mut list, away(), &tap(enter()));
    assert_eq!(again.opens(), [true]);
}

fn key_of(text: &str, modifiers: Modifiers) -> Event {
    key_with(letter(text), modifiers)
}
