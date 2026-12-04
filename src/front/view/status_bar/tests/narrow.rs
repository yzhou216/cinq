// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use unicode_width::UnicodeWidthStr;

use super::{
    super::{fit::shown, name},
    GO, YIELDING, add, before, opened,
};
use crate::{
    back::Workspace,
    front::{
        App,
        notice::{Notice, Words},
        update::Show,
    },
};

#[test]
fn a_notice_of_wide_and_accented_characters_never_runs_past_any_room() {
    let told = "Changed the name of cue Überraschung, 日本語のキュー | u: undo";
    let words = Words::naming("Changed the name of", "Überraschung, 日本語のキュー");
    let notice = Notice::new(words).answered(["u: undo".to_owned()]);
    (0..=told.width() + 12).for_each(|room| {
        let bar = shown(
            before([GO]),
            Some(notice.clone()),
            false,
            room,
            &YIELDING,
            &[],
        );
        assert!(bar.width() <= room, "{bar:?} in {room} columns");
    });
}

#[test]
fn the_hints_beside_a_name_never_run_past_any_room() {
    let app = App {
        show: Show::in_file("日本語のとても長い名前.cinq.toml"),
        workspace: Workspace::default().apply(add()),
        ..opened(false, false)
    };
    (0..120).for_each(|room| {
        let (_, hints) = name::shown(&app, room);
        assert!(hints.width() <= room, "{hints:?} in {room} columns");
    });
}

#[test]
fn a_notice_that_names_no_cue_is_never_cut_before_a_cue_in_a_name() {
    let notice = Notice::plain("Deleted the output Hall cue Box").answered(["u: undo".to_owned()]);
    (0..=60).for_each(|room| {
        let bar = shown(
            before([GO]),
            Some(notice.clone()),
            false,
            room,
            &YIELDING,
            &[],
        );
        assert!(!bar.contains("… cue Box"), "{bar:?} in {room} columns");
    });
}
