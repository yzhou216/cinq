// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{
    back::CueId,
    front::{App, Message, update::tests::show},
    testing::{loaded, sound},
};

#[test]
fn clock_ticks_only_while_a_cue_runs_that_no_pause_holds() {
    let idle = show(Some(CueId(1)));
    assert!(idle.ticks().is_none());
    let app = App {
        workspace: idle.workspace.apply(loaded(1, "sound.ogg", sound(10.0))),
        ..idle
    };
    let (running, _) = app.next(Message::Go);
    assert!(running.ticks().is_some());
    let (paused, _) = running.next(Message::PauseAll);
    assert!(paused.ticks().is_none());
    let (resumed, _) = paused.next(Message::ResumeAll);
    assert!(resumed.ticks().is_some());
}
