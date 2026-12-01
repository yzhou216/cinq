// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{Color, widget::pick_list::Status};

use super::*;
use crate::front::view::widget::dropdown::dropdown;

const BOX: Rectangle = Rectangle {
    x: 0.0,
    y: 0.0,
    width: 100.0,
    height: 30.0,
};

const WIDE: Rectangle = Rectangle {
    width: 400.0,
    ..BOX
};

fn empty<'a>(keymap: &'a Keymap) -> Dropdown<'a> {
    dropdown(OPTIONS, None, Message::Step, keymap)
}

#[test]
fn closed_list_draws_in_every_state_it_can_be_in() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    let viewport = Rectangle::with_size(Size::new(1000.0, 1000.0));
    let draw = |list: &Dropdown<'_>, rig: &mut Rig, cursor| {
        let Rig {
            tree,
            renderer,
            node,
        } = rig;
        list.drawn(
            tree,
            renderer,
            &Theme::Light,
            Layout::new(node),
            cursor,
            &viewport,
        );
    };
    draw(&list, &mut rig, away());
    draw(&list, &mut rig, over());
    rig.state().focused = true;
    draw(&list, &mut rig, away());
    rig.send(&mut list, over(), &click());
    assert!(rig.is_open());
    draw(&list, &mut rig, over());
    draw(&list.lit(true), &mut rig, away());
}

#[test]
fn chosen_name_is_drawn_in_the_text_color_and_a_long_one_is_cut_short() {
    let keymap = Keymap::default();
    let list = list(&keymap);
    let look = list.look(&Theme::Light, Status::Active);
    let (name, start, color) = list.name(&look, BOX);
    assert_eq!(name.content, OPTIONS[0].to_string());
    assert_eq!(color, look.text_color);
    assert_eq!(start.x, BOX.x + PADDING.left);
    let narrow = Rectangle { width: 20.0, ..BOX };
    let (cut, ..) = list.name(&look, narrow);
    assert!(cut.content.chars().count() <= name.content.chars().count());
}

#[test]
fn list_without_a_choice_shows_its_placeholder_in_the_color_it_is_given() {
    let keymap = Keymap::default();
    let plain = empty(&keymap).placeholder("Pick one");
    let look = plain.look(&Theme::Light, Status::Active);
    let (name, _, color) = plain.name(&look, WIDE);
    assert_eq!(name.content, "Pick one");
    assert_eq!(color, look.placeholder_color);
    let red = Color::from_rgb(1.0, 0.0, 0.0);
    let (_, _, color) = plain.placeholder_color(Some(red)).name(&look, BOX);
    assert_eq!(color, red);
    let (blank, ..) = empty(&keymap).name(&look, BOX);
    assert_eq!(blank.content, "");
}

#[test]
fn list_that_an_option_of_another_menu_depends_on_wears_the_highlight_colors() {
    let keymap = Keymap::default();
    let menu = iced::overlay::menu::default(&Theme::Light);
    let plain = list(&keymap);
    let lit = list(&keymap).lit(true);
    let look = lit.look(&Theme::Light, Status::Active);
    assert_eq!(look.background, menu.selected_background);
    assert_eq!(look.text_color, menu.selected_text_color);
    assert_eq!(look.handle_color, menu.selected_text_color);
    assert_ne!(
        plain.look(&Theme::Light, Status::Active).background,
        look.background
    );
}

#[test]
fn focused_list_has_the_border_of_a_focused_text_field_and_others_keep_theirs() {
    let keymap = Keymap::default();
    let look = list(&keymap).look(&Theme::Light, Status::Active);
    let kept = draw::focused_border(&look, &Theme::Light, false, false);
    assert_eq!(kept, look.border);
    let focused = draw::focused_border(&look, &Theme::Light, true, false);
    assert_ne!(focused, look.border);
}
