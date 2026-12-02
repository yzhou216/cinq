// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::front::app::{Held, Keyboard};

#[test]
fn the_notice_of_a_cue_gone_silent_outlasts_what_enter_does_but_a_plain_one_does_not() {
    let app = |sends: Option<Sends>| {
        App {
            workspace: rain().apply(Command::Edit(CueId(1), Edit::Sends(sends))),
            ..opened(false, false)
        }
        .typing_changed(|typing| {
            typing.with_keyboard(Keyboard::default().with_held(Held {
                any: true,
                check: true,
                ..Held::default()
            }))
        })
    };
    let room = 52;
    let silent = hints_in(&app(Some(Sends::new())), room);
    assert!(silent.contains("play nowhere"), "{silent}");
    assert!(
        silent.contains("leave") && !silent.contains("Enter"),
        "{silent}"
    );
    let plain = hints_in(&app(None), room);
    assert!(plain.contains("Enter: flip"), "{plain}");
}

#[test]
fn only_a_change_that_leaves_a_cue_silent_and_that_an_undo_has_not_taken_back_silences() {
    let silences = |sends: Option<Sends>, undone: bool| {
        let workspace = rain().apply(Command::Edit(CueId(1), Edit::Sends(sends)));
        let workspace = if undone {
            workspace.apply(Command::Undo)
        } else {
            workspace
        };
        silent(&App {
            workspace,
            ..App::default()
        })
    };
    assert!(silences(Some(Sends::new()), false));
    assert!(!silences(Some(Sends::new()), true));
    assert!(!silences(None, false));
}
