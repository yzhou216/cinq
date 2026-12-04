// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::front::{Direction, app::Keyboard, update::Stage};

/// Returns the places where the keys reach the update, with cue 1 playing
/// and standby on cue 2: the cue list, show mode, the help page, hint mode,
/// keys typed halfway, the stage window, and the outputs
fn places() -> Vec<(&'static str, App)> {
    vec![
        ("cues", playing()),
        ("show mode", locked(playing())),
        ("help page", helping(playing())),
        ("hint mode", playing().hinting().0),
        ("keys halfway", typing(playing(), "d")),
        (
            "stage window",
            App {
                stage: Stage::holding_keyboard(),
                ..playing()
            },
        ),
        (
            "outputs",
            playing().navigating(|navigation| navigation.with_outputs_shown(true)),
        ),
    ]
}

fn standby(app: &App) -> Option<CueId> {
    app.workspace.lists()[0].standby
}

fn fading(app: &App) -> bool {
    let runs = app.workspace.active();
    !runs.is_empty() && runs.iter().all(|run| run.fade.is_some())
}

fn paused(app: &App) -> Vec<bool> {
    app.workspace
        .active()
        .iter()
        .map(|run| run.paused)
        .collect()
}

#[test]
fn the_space_bar_fires_go_from_every_place() {
    assert_eq!(standby(&playing()), Some(CueId(2)));
    places().into_iter().for_each(|(place, app)| {
        let (gone, _) = app.typed(press(Key::Named(Named::Space)), false);
        assert_eq!(standby(&gone), Some(CueId(3)), "{place}");
    });
}

#[test]
fn escape_panics_from_every_place() {
    places()
        .into_iter()
        .chain([("search line", playing().searching(Direction::Forward).0)])
        .for_each(|(place, app)| {
            assert!(!fading(&app), "{place}");
            let (panicked, _) = app.typed(press(Key::Named(Named::Escape)), false);
            assert!(fading(&panicked), "{place}");
        });
}

#[test]
fn go_and_panic_after_a_count_or_with_a_menu_open_act_once() {
    let menu = playing().typing_changed(|typing| {
        typing.with_keyboard_changed(|keyboard: Keyboard| keyboard.with_menu(true))
    });
    let (gone, _) = typing_task(menu, "3 Space");
    assert_eq!(standby(&gone), Some(CueId(3)));
    let (panicked, _) = typing_task(playing(), "3 Escape");
    assert!(fading(&panicked));
}

#[test]
fn pause_all_and_resume_all_act_in_show_mode_and_over_the_outputs() {
    let outputs = playing().navigating(|navigation| navigation.with_outputs_shown(true));
    [locked(playing()), outputs].into_iter().for_each(|app| {
        let held = after(app, [Message::PauseAll]);
        assert_eq!(paused(&held), [true]);
        assert_eq!(paused(&after(held, [Message::ResumeAll])), [false]);
    });
}
