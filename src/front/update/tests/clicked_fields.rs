// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{after, show, typed_setting, with_sound};
use crate::{
    back::{Command, CueId, Edit},
    front::{App, Message, Setting},
};

const CUE: CueId = CueId(1);

/// Returns the interface with cue 1 playing at -30 dB
fn playing() -> App {
    let app = with_sound(show(Some(CUE)));
    let workspace = app.workspace.apply(Command::Edit(CUE, Edit::Level(-30.0)));
    after(App { workspace, ..app }, [Message::Go])
}

fn run_level(app: &App) -> Option<f32> {
    app.workspace.active_of(CUE).map(|active| active.level)
}

/// Returns the messages of a press of a mouse button inside the field of
/// `setting`, which come in this order
fn pressed_in(setting: Setting) -> [Message; 2] {
    [Message::ClickedIn(setting), Message::Clicked]
}

#[test]
fn click_in_a_level_field_does_not_move_a_playing_cue_by_the_half_typed_level() {
    let typed = typed_setting(playing(), Setting::Level(CUE), "-2");
    let clicked = after(typed, pressed_in(Setting::Level(CUE)));
    assert_eq!(run_level(&clicked), Some(-30.0));
    let finished = after(
        clicked,
        [Message::SettingTyped(Setting::Level(CUE), "-25".to_owned())],
    );
    let left = after(finished, [Message::Clicked]);
    assert_eq!(run_level(&left), Some(-25.0), "a click outside leaves it");
}

#[test]
fn click_in_the_file_field_does_not_stop_a_playing_cue_at_the_half_typed_path() {
    let typed = typed_setting(playing(), Setting::File(CUE), "sound.og");
    let clicked = after(typed, pressed_in(Setting::File(CUE)));
    assert!(clicked.workspace.active_of(CUE).is_some());
}

#[test]
fn click_in_another_field_leaves_the_field_that_was_typed_in() {
    let typed = typed_setting(playing(), Setting::Level(CUE), "-2");
    let other = Setting::File(CUE);
    let clicked = after(typed, pressed_in(other));
    assert_eq!(run_level(&clicked), Some(-2.0));
}

#[test]
fn a_press_inside_a_field_counts_for_one_click_only() {
    let typed = typed_setting(playing(), Setting::Level(CUE), "-2");
    let clicked = after(typed, pressed_in(Setting::Level(CUE)));
    let again = after(clicked, [Message::Clicked]);
    assert_eq!(run_level(&again), Some(-2.0));
}

#[test]
fn click_elsewhere_tells_why_a_level_that_reads_as_none_was_dropped() {
    let typed = typed_setting(playing(), Setting::Level(CUE), "loud");
    let clicked = after(typed, [Message::Clicked]);
    assert!(clicked.typing.typed().is_none());
    assert!(clicked.notices.unapplied.is_some());
}
