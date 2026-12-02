// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::front::view::widget::probe::key_press;

fn repeated_enter() -> Event {
    key_press(enter(), Modifiers::empty(), None, true)
}

#[test]
fn enter_held_down_opens_the_menu_once_and_its_repeats_leave_it_open() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.state().focused = true;
    rig.send(&mut list, away(), &tap(enter()));
    assert!(rig.is_open());
    let again = rig.send(&mut list, away(), &repeated_enter());
    assert!(again.steps().is_empty(), "a repeat picks nothing");
    assert!(
        rig.is_open(),
        "the menu stays open for the operator to read"
    );
}

#[test]
fn enter_held_down_after_a_pick_does_not_open_the_menu_again() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.send(&mut list, over(), &click());
    let pick = rig.send(&mut list, away(), &tap(enter()));
    assert_eq!(pick.opens(), [false]);
    rig.send(&mut list, away(), &redrawn());
    let again = rig.send(&mut list, away(), &repeated_enter());
    assert!(again.opens().is_empty(), "a repeat opens nothing");
    assert!(!rig.is_open());
}
