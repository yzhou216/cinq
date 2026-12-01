// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{operators::rows, *};
use crate::back::{Cue, Kind};

/// Returns a show of one cue of each kind that a file chooser serves, as
/// the cues 1 to 3, with cue 1 selected
fn files() -> App {
    let cue = |id: u32, kind: Kind| Cue::new(CueId(id), id.to_string(), kind, "").build();
    one_list(
        vec![
            cue(1, Kind::Audio),
            cue(2, Kind::Video),
            cue(3, Kind::Picture),
        ],
        Some(CueId(1)),
    )
}

// Opening builds a file chooser, which rfd builds only on the main thread on
// Darwin
#[cfg(not(target_os = "macos"))]
#[test]
fn the_chooser_opens_for_a_cue_of_every_kind_and_holds_the_keyboard() {
    (1..=3).for_each(|id| {
        let (app, task) = files().handled(Message::ChooseFile(CueId(id)));
        assert!(app.choosing && task.units() > 0, "cue {id}");
        let (_, again) = app.handled(Message::ChooseFile(CueId(id)));
        assert_eq!(again.units(), 0, "cue {id}");
    });
}

#[test]
fn a_cue_that_is_gone_closes_the_chooser_at_once() {
    let (app, task) = files().handled(Message::ChooseFile(CueId(9)));
    assert!(app.choosing && task.units() > 0);
    let (closed, _) = app.handled(Message::ChooserClosed);
    assert!(!closed.choosing);
}

#[test]
fn moving_deleting_and_indenting_need_a_selection() {
    let none = || one_list(files().current().cues.clone(), None);
    [
        Message::Move(1),
        Message::Delete(2),
        Message::Indent(1),
        Message::Outdent(1),
    ]
    .into_iter()
    .for_each(|message| {
        let app = after(none(), [message.clone()]);
        assert_eq!(rows(&app), [1, 2, 3], "{message:?}");
        assert_eq!(app.navigation.selected(), None, "{message:?}");
    });
}
