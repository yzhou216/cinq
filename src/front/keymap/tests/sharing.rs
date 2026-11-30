// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Arc;

use super::*;
use crate::front::App;

#[test]
fn defaults_share_one_set_of_bindings() {
    assert!(Arc::ptr_eq(
        &Keymap::default().bindings,
        &Keymap::default().bindings
    ));
}

// Every update builds a default state to take the real one out with
#[test]
fn taking_the_state_parses_no_keymap() {
    let mut app = App::default();
    let taken = std::mem::take(&mut app);
    assert!(Arc::ptr_eq(
        &app.config.keymap.bindings,
        &Keymap::default().bindings
    ));
    assert!(Arc::ptr_eq(
        &taken.config.keymap.bindings,
        &app.config.keymap.bindings
    ));
}

#[test]
fn rebinding_leaves_the_shared_bindings_alone() {
    let before = Keymap::default().keys(Action::Next).to_vec();
    let rebound = Keymap::default().with(Action::Next, vec![keys("e")]);
    assert_ne!(rebound.keys(Action::Next), before);
    assert_eq!(Keymap::default().keys(Action::Next), before);
}
