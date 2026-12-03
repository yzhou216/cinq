// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod adding;
mod cancel;
mod clicked_fields;
mod clipboard;
mod clipped;
mod clock;
mod closing;
mod collapsed;
mod collapsed_changes;
mod collapsed_expanding;
mod collapsed_go;
mod collapsed_modes;
mod collapsed_search;
mod collapsed_standby;
mod collapsed_walk;
mod counts;
mod devices;
mod entering;
mod field_runs;
mod file_choosing;
pub(in crate::front::update) mod focused_cue;
mod folding;
mod grouping;
mod help_page;
mod hints;
mod history;
mod inputs;
mod loading;
mod matches;
mod naming;
mod new_kind;
mod operators;
mod output_editing;
mod output_moves;
mod output_names;
mod output_places;
mod output_rows;
mod output_stranded;
mod outputs;
mod paging;
mod remote;
pub(in crate::front::update) mod screen;
mod scrolling;
mod search;
mod search_columns;
mod search_forms;
mod search_line;
mod search_places;
mod search_unselected;
mod selection;
mod show_mode;
mod side_buttons;
mod stale_selection;
mod stopping;
mod tabs;
mod titles;
mod transport;
mod typed_levels;
mod unapplied;
mod viewing;
mod waiting;

use std::ops::RangeInclusive;

use iced::{
    Task,
    keyboard::{Key, Modifiers, key::Named},
    window,
};

use crate::{
    back::{Cue, CueId, CueList, Place, Workspace},
    front::{
        App, Message, Report, Setting, Tab,
        app::{Held, Navigation},
        format,
        keymap::{Press, sequence},
    },
    testing::{audio, fresh, loaded, sound},
};

use entering::{after, typed_into, typed_setting, typing_task};
pub(super) use entering::{field_keys, typing};

/// Returns the state of the interface with `selected` selected in a show of
/// two lists of audio cues, numbered as they are identified: twelve in
/// Main, and two from twenty in Preshow
pub(super) fn show(selected: Option<CueId>) -> App {
    let cues = |ids: RangeInclusive<u32>| ids.map(audio).collect();
    App {
        workspace: Workspace::new(vec![
            CueList::new("Main", cues(1..=12)),
            CueList::new("Preshow", cues(20..=21)),
        ]),
        navigation: Navigation::default().with_selected(selected),
        ..App::default()
    }
}

fn chord(key: Key, modifiers: Modifiers) -> Press {
    Press::from_key(&key, modifiers).expect("keys in the tests are named")
}

pub(super) fn press(key: Key) -> Press {
    chord(key, Modifiers::empty())
}

fn told(app: &App) -> String {
    let (_, change) = app.workspace.latest_change().expect("a change");
    format::change(&app.workspace, change).to_string()
}

fn noticed(app: &App) -> String {
    let (_, change) = app.workspace.latest_change().expect("a change");
    let facts = format::consequences_of(&app.workspace, change);
    format::leading(facts, &format::change(&app.workspace, change).to_string())
}

/// Returns what the status bar tells of the last copy or cut, and whether it
/// was a cut
fn on_clipboard(app: &App) -> Option<(&str, bool)> {
    app.notices
        .clipped
        .as_ref()
        .map(|clipped| (clipped.told.as_str(), clipped.cut))
}

fn held(app: &App) -> Vec<u32> {
    app.clipboard.cues.iter().map(|cue| cue.id.0).collect()
}

fn helping(app: App) -> App {
    app.typing_changed(|typing| typing.with_help(true))
}

fn windowed(app: App) -> (App, window::Id) {
    let main = window::Id::unique();
    (
        App {
            main: Some(main),
            ..app
        },
        main,
    )
}

fn locked(app: App) -> App {
    after(app, [Message::ShowMode(true)])
}

fn on_levels(selected: Option<CueId>) -> App {
    let app = show(selected);
    App {
        navigation: app.navigation.with_tab(Tab::Levels),
        ..app
    }
}

fn one_list(cues: Vec<Cue>, selected: Option<CueId>) -> App {
    App {
        workspace: fresh(cues),
        navigation: Navigation::default().with_selected(selected),
        ..App::default()
    }
}

fn crowded(count: u32) -> App {
    one_list((1..=count).map(audio).collect(), Some(CueId(1)))
}

/// Returns the state with the sound of cue 1 loaded, ten seconds long
fn with_sound(app: App) -> App {
    App {
        workspace: app.workspace.apply(loaded(1, "sound.ogg", sound(10.0))),
        ..app
    }
}

fn playing() -> App {
    after(with_sound(show(Some(CUE))), [Message::Go])
}

/// Cue 1, which the tests that edit and run one cue pick
const CUE: CueId = CueId(1);

/// Returns the level at which [`CUE`] runs, or none while it does not
fn run_level(app: &App) -> Option<f32> {
    app.workspace.active_of(CUE).map(|active| active.level)
}

impl App {
    pub(in crate::front::update) fn can_go_back(&self) -> bool {
        self.back_to().is_some()
    }

    pub(in crate::front::update) fn can_go_forward(&self) -> bool {
        self.forward_to().is_some()
    }
}
