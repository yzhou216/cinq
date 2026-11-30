// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::advanced::widget::{Id, operation::Focusable};

use super::*;

/// Operation that asks the list for the keyboard
#[derive(Default)]
struct Reaching {
    custom: Option<Rectangle>,
    focusable: bool,
}

impl Operation for Reaching {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, bounds: Rectangle, _state: &mut dyn std::any::Any) {
        self.custom = Some(bounds);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.focusable = true;
        state.focus();
    }
}

#[test]
fn keys_that_move_between_fields_reach_the_list_and_give_it_the_keyboard() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    let mut reaching = Reaching::default();
    let Rig {
        tree,
        renderer,
        node,
    } = &mut rig;
    list.operate(tree, Layout::new(node), renderer, &mut reaching);
    assert_eq!(reaching.custom, Some(Rectangle::with_size(node.size())));
    assert!(reaching.focusable);
    assert!(rig.state().focused);
}

#[test]
fn list_is_as_wide_as_its_widest_name_and_arrow_and_cut_short_where_room_is_short() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    let widest = list.widest();
    let Rig { tree, renderer, .. } = &mut rig;
    let mut laid_out = |width: f32| {
        let limits = layout::Limits::new(Size::ZERO, Size::new(width, 500.0));
        list.layout(tree, renderer, &limits).size()
    };
    let roomy = laid_out(1000.0);
    assert_eq!(roomy.width, widest + ARROW + PADDING.x());
    assert_eq!(roomy.height, line_height() + PADDING.y());
    assert_eq!(laid_out(20.0).width, 20.0);
    assert_eq!(
        list.size(),
        Size::new(Length::Shrink, Length::Shrink),
        "the size that iced asks for first"
    );
}

#[test]
fn pointer_over_the_list_shows_the_hand_and_elsewhere_the_arrow() {
    let keymap = Keymap::default();
    let list = list(&keymap);
    let rig = Rig::new(&list);
    let interaction = |cursor| {
        list.mouse_interaction(
            &rig.tree,
            Layout::new(&rig.node),
            cursor,
            &Rectangle::with_size(Size::new(1000.0, 1000.0)),
            &rig.renderer,
        )
    };
    assert_eq!(interaction(over()), mouse::Interaction::Pointer);
    assert_eq!(interaction(away()), mouse::Interaction::default());
}

#[test]
fn the_list_has_an_overlay_only_while_its_menu_is_open() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    let viewport = Rectangle::with_size(Size::new(1000.0, 1000.0));
    let has_overlay = |list: &mut Dropdown<'_>, rig: &mut Rig| {
        let Rig {
            tree,
            renderer,
            node,
        } = rig;
        list.overlay(tree, Layout::new(node), renderer, &viewport, Vector::ZERO)
            .is_some()
    };
    assert!(!has_overlay(&mut list, &mut rig));
    rig.send(&mut list, over(), &click());
    assert!(has_overlay(&mut list, &mut rig));
}
