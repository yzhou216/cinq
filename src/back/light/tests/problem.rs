// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::mpsc;

use super::{super::Lights, universes};

fn lights(numbers: &[u16]) -> Lights {
    Lights {
        sent: universes(numbers),
        sender: mpsc::channel().0,
        problem: None,
    }
}

#[test]
fn problem_shows_once_told_while_the_patch_has_an_instrument() {
    let mut lights = lights(&[1]);
    assert_eq!(lights.problem(), None);
    lights.told(Some("no network".into()));
    assert_eq!(lights.problem(), Some("no network"));
    lights.told(None);
    assert_eq!(lights.problem(), None);
}

#[test]
fn problem_is_hidden_while_the_patch_is_empty() {
    let mut lights = lights(&[]);
    lights.told(Some("no network".into()));
    assert_eq!(lights.problem(), None);
}
