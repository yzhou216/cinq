// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::Size;

use super::{opened, stage_of};
use crate::{
    back::CueId,
    front::{App, MAIN_SIZE, Message, Report, STAGE_SIZE},
};

#[test]
fn stage_window_changing_size_leaves_the_cue_list_as_it_is() {
    let open = opened();
    let open = App {
        navigation: open.navigation.with_selected(Some(CueId(1))),
        ..open
    };
    let stage = stage_of(&open);
    let main = open.main.expect("the main window opens");
    let (open, unmoved) = open.handled(Message::Report(Report::Resized(stage, STAGE_SIZE)));
    assert_eq!(unmoved.units(), 0);
    let (_, revealing) = open.handled(Message::Report(Report::Resized(main, MAIN_SIZE)));
    assert_eq!(revealing.units(), 2);
}

#[test]
fn stage_window_minimized_and_then_closed_is_no_longer_drawn() {
    let open = opened();
    let stage = stage_of(&open);
    let main = open.main.expect("the main window opens");
    assert_eq!(open.drawn_windows(), [main, stage]);
    let (minimized, _) = open.handled(Message::Report(Report::Resized(stage, Size::ZERO)));
    assert_eq!(minimized.drawn_windows(), [main]);
    let (closed, _) = minimized.handled(Message::Closed(stage));
    assert!(closed.minimized.is_empty());
    assert_eq!(closed.drawn_windows(), [main]);
}
