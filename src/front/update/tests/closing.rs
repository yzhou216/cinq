// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{show, typed_setting, windowed, with_sound};
use crate::{
    back::CueId,
    front::{App, Message, Setting},
};

const CUE: CueId = CueId(1);

fn level(app: &App) -> Option<f32> {
    app.workspace.cue(CUE).map(|cue| cue.level)
}

#[test]
fn closing_the_main_window_applies_the_level_typed_into_a_field() {
    let (app, main) = windowed(with_sound(show(Some(CUE))));
    let typed = typed_setting(app, Setting::Level(CUE), "-25");
    assert_ne!(level(&typed), Some(-25.0), "the field still holds the text");
    let (closed, _) = typed.next(Message::Closed(main));
    assert_eq!(level(&closed), Some(-25.0));
    assert_eq!(closed.typing.typed(), None);
}
