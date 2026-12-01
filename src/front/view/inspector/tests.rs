// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{LEAST_HEIGHT, height, time_tab::no_file};
use crate::back::Kind;

#[test]
fn a_cue_with_a_duration_tells_on_the_time_tab_where_it_is() {
    assert!(no_file(Kind::Light).contains("Duration on the Basics tab"));
    assert!(no_file(Kind::Fade).contains("fade time"));
    assert!(no_file(Kind::Wait).contains("how long they wait"));
    assert_eq!(no_file(Kind::Memo), "Memo cues play no file");
}

#[test]
fn the_inspector_keeps_its_least_height_until_a_quarter_of_the_window_is_more() {
    assert_eq!(height(768.0), LEAST_HEIGHT);
    assert_eq!(height(960.0), LEAST_HEIGHT);
    assert_eq!(height(1440.0), 360.0);
}
