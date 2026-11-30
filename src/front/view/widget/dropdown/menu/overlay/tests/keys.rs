// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::keyboard::key::Named;

use super::*;
use crate::front::view::widget::dropdown::testing::key_with;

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
