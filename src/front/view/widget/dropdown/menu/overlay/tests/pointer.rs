// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::Point;

use super::*;
use crate::front::view::widget::dropdown::testing::{click, moved};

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
