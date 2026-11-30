// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of where the menu opens, of how it scrolls its highlight into view,
//! and of what it does with the keys and the mouse as an iced overlay

use iced::{
    Point,
    advanced::clipboard,
    keyboard::{Key, key::Named},
};

use super::*;
use crate::front::{
    keymap::Keymap,
    view::widget::{
        dropdown::{
            dropdown,
            menu::Shared,
            testing::{Sent, click, key_with, moved, sent, tap},
        },
        probe::renderer,
    },
};

/// Size of the window of the menus in these tests
const WINDOW: Size = Size::new(300.0, 200.0);

fn row() -> f32 {
    line_height() + PADDING.y()
}

fn target(x: f32, y: f32) -> Rectangle {
    Rectangle::new(Point::new(x, y), Size::new(100.0, 30.0))
}

/// Opens a menu of `count` options, the first of them selected, under
/// `target` in [`WINDOW`], lays it out, and returns what `act` makes of it,
/// given the menu, its layout, and a renderer
fn shown<R>(
    count: isize,
    target: Rectangle,
    act: impl FnOnce(&mut Menu<'_>, &layout::Node, &mut Renderer) -> R,
) -> R {
    let keymap = Keymap::default();
    let shared = Shared::default();
    let list = dropdown(
        (0..count).collect::<Vec<_>>(),
        Some(0),
        Message::Step,
        &keymap,
    );
    let choice = Choice::new(&list, &shared);
    choice.open(&mut Shell::new(&mut Vec::new()));
    let mut tree = Tree::empty();
    let mut renderer = renderer();
    let mut menu = Menu::new(choice, &mut tree, target);
    let node = menu.layout(&renderer, WINDOW);
    act(&mut menu, &node, &mut renderer)
}

fn update(
    menu: &mut Menu<'_>,
    node: &layout::Node,
    renderer: &Renderer,
    cursor: mouse::Cursor,
    event: &Event,
) -> Sent {
    sent(|shell| {
        menu.update(
            event,
            Layout::new(node),
            cursor,
            renderer,
            &mut clipboard::Null,
            shell,
        );
    })
}

fn pressing(menu: &mut Menu<'_>, node: &layout::Node, renderer: &Renderer, key: Key) -> Sent {
    update(menu, node, renderer, mouse::Cursor::Unavailable, &tap(key))
}

/// Operation that reads how far the menu has scrolled
struct Scrolled(Option<f32>);

impl Operation for Scrolled {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn operation::Scrollable,
    ) {
        self.0 = Some(translation.y);
    }
}

fn scrolled(menu: &mut Menu<'_>, node: &layout::Node, renderer: &Renderer) -> f32 {
    let mut read = Scrolled(None);
    menu.content
        .as_widget_mut()
        .operate(menu.tree, Layout::new(node), renderer, &mut read);
    read.0.expect("the menu holds a scrollable")
}

#[test]
fn menu_is_as_wide_as_its_names_need_and_no_wider_than_the_window() {
    assert_eq!(width(100.0, 50.0, 300.0), 100.0, "as wide as the list");
    assert_eq!(width(10.0, 50.0, 300.0), 50.0 + PADDING.x());
    assert_eq!(
        width(100.0, 400.0, 300.0),
        300.0,
        "no wider than the window"
    );
    assert_eq!(columns(PADDING.x()), 0);
    assert_eq!(columns(0.0), 0, "less than the padding leaves no column");
    assert_eq!(columns(PADDING.x() + 5.5 * char_width()), 5);
}

#[test]
fn menu_opens_below_the_list_or_above_it_wherever_there_is_more_room() {
    let below = shown(50, target(20.0, 0.0), |menu, node, _| {
        (node.bounds(), menu.choice.shared.fit.get())
    });
    assert_eq!((below.0.x, below.0.y), (20.0, 30.0));
    assert!(below.0.height <= WINDOW.height - 30.0);
    assert!(
        (1..50).contains(&below.1),
        "fewer options fit than there are"
    );
    let above = shown(50, target(20.0, 170.0), |_, node, _| node.bounds());
    assert!((above.y + above.height - 170.0).abs() < 0.5);
}

#[test]
fn menu_under_a_list_at_the_right_edge_moves_left_to_stay_in_the_window() {
    let bounds = shown(3, target(280.0, 0.0), |_, node, _| node.bounds());
    assert!(bounds.x < 280.0);
    assert!(bounds.x + bounds.width <= WINDOW.width + 0.5);
}

#[test]
fn keys_move_the_highlight_and_the_menu_scrolls_as_little_as_it_takes_to_show_it() {
    shown(50, target(0.0, 0.0), |menu, node, renderer| {
        let height = node.size().height;
        assert_eq!(scrolled(menu, node, renderer), 0.0);
        let last = pressing(menu, node, renderer, Key::Named(Named::End));
        assert!(last.captured);
        assert_eq!(menu.choice.highlighted(), Some(49));
        let bottom = scrolled(menu, node, renderer);
        assert!(bottom > 0.0);
        assert!(
            bottom <= 49.0 * row() + 0.5,
            "the row is not above the view"
        );
        assert!(50.0 * row() <= bottom + height + 0.5, "the row is in view");
        pressing(menu, node, renderer, Key::Character("k".into()));
        assert_eq!(menu.choice.highlighted(), Some(48));
        assert_eq!(scrolled(menu, node, renderer), bottom, "a row in view");
        pressing(menu, node, renderer, Key::Named(Named::Home));
        assert_eq!(scrolled(menu, node, renderer), 0.0);
        pressing(menu, node, renderer, Key::Named(Named::PageDown));
        let page = menu.choice.shared.fit.get();
        assert_eq!(menu.choice.highlighted(), Some(page));
    });
}

#[test]
fn mouse_highlights_the_row_under_it_and_a_press_on_it_picks_the_row() {
    let picked = shown(3, target(0.0, 0.0), |menu, node, renderer| {
        let at = Point::new(node.bounds().x + 5.0, node.bounds().y + 1.5 * row());
        let cursor = mouse::Cursor::Available(at);
        update(menu, node, renderer, cursor, &moved(at));
        assert_eq!(menu.choice.highlighted(), Some(1));
        assert_eq!(
            menu.mouse_interaction(Layout::new(node), cursor, renderer),
            mouse::Interaction::Pointer
        );
        let pick = update(menu, node, renderer, cursor, &click());
        assert!(!menu.choice.shared.is_open());
        pick
    });
    assert_eq!(picked.steps(), [1]);
    assert_eq!(picked.opens(), [false]);
}

#[test]
fn click_beside_the_menu_closes_it_and_only_one_on_the_list_is_kept_from_acting() {
    [
        (Point::new(250.0, 190.0), false),
        (Point::new(10.0, 10.0), true),
    ]
    .into_iter()
    .for_each(|(at, captured)| {
        let beside = shown(3, target(0.0, 0.0), |menu, node, renderer| {
            let cursor = mouse::Cursor::Available(at);
            let beside = update(menu, node, renderer, cursor, &click());
            assert!(!menu.choice.shared.is_open());
            beside
        });
        assert_eq!(beside.opens(), [false], "{at:?}");
        assert_eq!(beside.captured, captured, "{at:?}");
    });
}

#[test]
fn escape_and_space_close_the_menu_unkept_and_enter_picks_the_highlight() {
    [Named::Escape, Named::Space].into_iter().for_each(|key| {
        let closing = shown(3, target(0.0, 0.0), |menu, node, renderer| {
            pressing(menu, node, renderer, Key::Named(key))
        });
        assert_eq!(closing.opens(), [false], "{key:?}");
        assert!(!closing.captured, "{key:?}");
    });
    let pick = shown(3, target(0.0, 0.0), |menu, node, renderer| {
        pressing(menu, node, renderer, Key::Named(Named::Enter))
    });
    assert_eq!(pick.steps(), [0]);
    assert!(pick.captured);
}

#[test]
fn menu_that_is_closed_leaves_every_event_alone() {
    let left = shown(3, target(0.0, 0.0), |menu, node, renderer| {
        menu.choice.shared.open.set(false);
        pressing(menu, node, renderer, Key::Named(Named::Enter))
    });
    assert!(left.messages.is_empty());
    assert!(!left.captured);
}

#[test]
fn menu_draws_its_rows_and_the_highlight_into_a_renderer() {
    shown(3, target(0.0, 0.0), |menu, node, renderer| {
        let style = renderer::Style::default();
        menu.draw(
            renderer,
            &Theme::Light,
            &style,
            Layout::new(node),
            mouse::Cursor::Unavailable,
        );
    });
}

#[test]
fn control_keys_of_a_menu_reach_the_overlay_as_they_reach_the_list() {
    let dismissed = shown(3, target(0.0, 0.0), |menu, node, renderer| {
        update(
            menu,
            node,
            renderer,
            mouse::Cursor::Unavailable,
            &key_with(Key::Character("e".into()), iced::keyboard::Modifiers::CTRL),
        )
    });
    assert_eq!(dismissed.opens(), [false]);
    assert!(dismissed.captured);
}
