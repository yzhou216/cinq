// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{
    Element, Event, Point, Rectangle, Size,
    advanced::{
        Shell,
        clipboard::Null,
        layout::{self, Layout},
        widget::Tree,
    },
    mouse,
    widget::space,
};

use super::clicked_in;
use crate::{
    back::CueId,
    front::{Message, Setting, view::widget::probe::renderer},
};

const SETTING: Setting = Setting::Level(CueId(1));

/// Returns the messages that a press of `button` with the cursor at `at`
/// publishes, over a field of ten points square
fn pressed(button: mouse::Button, at: Point) -> Vec<Message> {
    let mut element: Element<'_, Message> = clicked_in(space(), SETTING);
    let mut tree = Tree::new(element.as_widget());
    let node = layout::Node::new(Size::new(10.0, 10.0));
    let mut messages = Vec::new();
    element.as_widget_mut().update(
        &mut tree,
        &Event::Mouse(mouse::Event::ButtonPressed(button)),
        Layout::new(&node),
        mouse::Cursor::Available(at),
        &renderer(),
        &mut Null,
        &mut Shell::new(&mut messages),
        &Rectangle::default(),
    );
    messages
}

#[test]
fn a_press_inside_the_field_tells_the_setting() {
    let messages = pressed(mouse::Button::Left, Point::new(5.0, 5.0));
    assert!(matches!(messages[..], [Message::ClickedIn(SETTING)]));
}

#[test]
fn a_press_outside_the_field_tells_nothing() {
    assert!(pressed(mouse::Button::Left, Point::new(15.0, 5.0)).is_empty());
}
