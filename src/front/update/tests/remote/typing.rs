// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::{back::Edit, front::Setting};

const CUE: CueId = CueId(1);

/// Returns the interface with cue 1 selected and playing at -30 dB
fn playing() -> App {
    playable(Some(CUE))
        .send(Command::Edit(CUE, Edit::Level(-30.0)))
        .send(Command::Start(CUE))
}

fn run_level(app: &App) -> Option<f32> {
    app.workspace.active_of(CUE).map(|active| active.level)
}

#[test]
fn command_that_leaves_the_field_alone_does_not_apply_the_half_typed_level_of_a_playing_cue() {
    let commands = [
        Remote::Pause,
        Remote::Resume,
        Remote::Stop("2".into()),
        Remote::PauseCue("2".into()),
        Remote::ResumeCue("2".into()),
        Remote::Start("21".into()),
    ];
    for command in commands {
        let typed = typed_setting(playing(), Setting::Level(CUE), "-2");
        let app = remote(typed, command.clone());
        assert_eq!(run_level(&app), Some(-30.0), "{command:?}");
    }
}

#[test]
fn command_for_a_cue_that_no_cue_has_leaves_the_half_typed_level_waiting() {
    let typed = typed_setting(playing(), Setting::Level(CUE), "-2");
    let app = remote(typed, Remote::Stop("99".into()));
    assert!(app.typing.typed().is_some());
    assert_eq!(run_level(&app), Some(-30.0));
}

#[test]
fn command_that_leaves_the_field_alone_keeps_the_text_waiting_until_the_field_is_left() {
    let typed = typed_setting(playing(), Setting::Level(CUE), "-2");
    let app = remote(typed, Remote::Pause);
    assert!(app.typing.typed().is_some());
    let left = after(app, [Message::Clicked]);
    assert_eq!(run_level(&left), Some(-2.0));
}

#[test]
fn go_panic_and_playhead_apply_the_half_typed_level_at_once() {
    let level = |app: &App| {
        app.workspace
            .cues()
            .find(|cue| cue.id == CUE)
            .map(|cue| cue.level)
    };
    for command in [Remote::Go, Remote::Panic, Remote::Playhead("21".into())] {
        let typed = typed_setting(playing(), Setting::Level(CUE), "-2");
        let app = remote(typed, command.clone());
        assert_eq!(level(&app), Some(-2.0), "{command:?}");
    }
}

#[test]
fn start_of_the_cue_with_a_half_typed_level_fires_it_at_its_old_level_and_moves_it_on_leaving() {
    // cinq(5) promises that a start leaves the field alone, and that a typed
    // level applies on leaving as an edit, which moves a playing cue by the
    // change
    let typed = typed_setting(playable(Some(CUE)), Setting::Level(CUE), "-2");
    let app = remote(typed, Remote::Start("1".into()));
    assert_eq!(run_level(&app), Some(0.0));
    let left = after(app, [Message::Clicked]);
    assert_eq!(run_level(&left), Some(-2.0));
}
