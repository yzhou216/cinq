// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns the action that typing `keys` one after another completes
fn completed(keymap: &Keymap, keys: &[Press]) -> Option<Action> {
    keys.iter()
        .fold(Outcome::default(), |outcome, &press| {
            keymap.parse(&outcome.pending, press)
        })
        .action
        .map(|(action, _)| action)
}

#[test]
fn every_key_that_the_help_page_lists_acts_as_its_action_in_the_shipped_keymap() {
    let keymap = Keymap::default();
    let wrong: Vec<_> = keymap
        .typable()
        .filter(|&(action, keys)| completed(&keymap, keys) != Some(action))
        .map(|(action, keys)| (action.name(), written(keys)))
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn the_keys_that_another_action_holds_are_left_out_of_the_list_and_the_hint() {
    let held = Keymap::default().with(Action::Undo, vec![keys("j"), keys("u")]);
    assert_eq!(held.key(Action::Undo).as_deref(), Some("u"));
    assert_eq!(held.listed(Action::Undo), "u");
    assert_eq!(held.hint(Action::Undo, "undo").as_deref(), Some("u: undo"));
    let all = Keymap::default().with(Action::Undo, vec![keys("j")]);
    assert_eq!(all.key(Action::Undo), None);
    assert_eq!(all.listed(Action::Undo), "none");
}

#[test]
fn a_sequence_that_a_shorter_key_cuts_short_is_left_out_as_well() {
    let keymap = Keymap::default().with(Action::Redo, vec![keys("j k"), keys("Control+r")]);
    assert_eq!(keymap.listed(Action::Redo), "Control+r");
}

#[test]
fn a_key_of_the_menu_that_a_move_holds_is_left_out() {
    let keymap = Keymap::default().with(Action::Pick, vec![keys("j"), keys("Tab")]);
    assert_eq!(keymap.listed(Action::Pick), "Tab");
}
