// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod cancel;
mod clashes;
mod consistent;
mod dropping;
mod file;
mod listed;
mod manual;
mod messages;
mod naming;
mod notation;
mod operators;
mod sharing;
mod typing;
mod viewing;

use itertools::Itertools;
use strum::VariantArray;

use super::{
    Action, Keymap, Press, Rows, binding, declared, desk,
    press::{sequence, shown, written},
    typing::Outcome,
};
use crate::front::config;

fn keys(text: &str) -> Vec<Press> {
    sequence(text).expect("keys in the tests are valid")
}

fn one(text: &str) -> Option<Press> {
    keys(text).first().copied()
}

fn press(text: &str) -> Press {
    one(text).expect("a key")
}

impl Keymap {
    fn conflicts(&self) -> Vec<String> {
        self.clashes().into_iter().map(|(_, said)| said).collect()
    }
}

fn listed(action: Action) -> String {
    Keymap::default().listed(action)
}

fn typed_on(keymap: &Keymap, text: &str) -> Outcome {
    keys(text)
        .into_iter()
        .fold(Outcome::default(), |outcome, press| {
            keymap.parse(&outcome.pending, press)
        })
}

fn typed(text: &str) -> Outcome {
    typed_on(&Keymap::default(), text)
}

fn action(text: &str) -> Option<(Action, Option<usize>)> {
    typed(text).action
}

/// Returns what can follow the keys typed so far, as the box of the help
/// page lists it, with the operator that a motion completes
fn following(keymap: &Keymap, text: &str) -> Vec<(String, Action, Option<Action>)> {
    keymap
        .continuations(&keys(text))
        .map(|(rest, action, operator)| (written(rest), action, operator))
        .collect()
}

fn assert_actions(wanted: &[(&str, Action, Option<usize>)]) {
    wanted.iter().for_each(|&(text, action, count)| {
        assert_eq!(typed(text).action, Some((action, count)), "{text}");
    });
}

#[test]
fn open_is_control_l_in_vi_since_control_o_goes_back() {
    assert_eq!(listed(Action::Open), "Control+l");
    assert_eq!(listed(Action::Back), "Control+o");
}

#[test]
fn back_and_forward_keys_follow_vim_and_the_browsers_and_act_in_fields() {
    assert_eq!(listed(Action::Forward), "Control+i");
    let acting = |text: &str| Keymap::default().acts_in_fields(press(text));
    assert!(acting("Control+o") && acting("Control+i"));
}

#[test]
fn question_mark_and_f1_show_the_help_and_search_up_has_no_key() {
    assert_eq!(listed(Action::Help), "?, F1");
    assert_eq!(listed(Action::SearchBackward), "none");
    let keymap = Keymap::default();
    assert_eq!(keymap.alone(press("?")), Some(Action::Help));
    assert!(!keymap.acts_in_fields(press("?")));
    assert!(!keymap.acts_when_captured(press("?"), true));
}
