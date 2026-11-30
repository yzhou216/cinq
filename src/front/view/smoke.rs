// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke tests of the views: each builds, lays out, and draws the main
//! window or the stage window on a renderer without a window, across the
//! states and sizes of a show, so that a panic in a view, which would end
//! cinq during a show, fails a test instead
//!
//! The text that the tests read is the text of the text fields, which is all
//! that the widgets of the views report to an operation.

use std::collections::BTreeMap;

use iced::{
    Point, Rectangle, Size,
    advanced::widget::{Id, Operation, operation::TextInput},
    mouse::Cursor,
};
use strum::VariantArray;

use super::{hint, stage, view, widget::probe::Rig};
use crate::{
    back::{
        Command, Cue, CueId, Fault, InstrumentId, Kind, OutputId, PatchEdit, Workspace, fresh,
        loaded, silent, sound,
    },
    front::{App, Problems, Tab, update::Hints},
};

/// Window sizes from the smallest that cinq meets to a 4K display
const SIZES: [(f32, f32); 8] = [
    (320.0, 240.0),
    (480.0, 320.0),
    (800.0, 600.0),
    (1024.0, 768.0),
    (1366.0, 768.0),
    (1920.0, 1080.0),
    (2560.0, 1440.0),
    (3840.0, 2160.0),
];

const USUAL: Size = Size::new(1024.0, 768.0);

/// Collects the text of the text fields
#[derive(Default)]
struct Texts(Vec<String>);

impl Operation for Texts {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn TextInput) {
        self.0.push(state.text().to_owned());
    }

    fn text(&mut self, _id: Option<&Id>, _bounds: Rectangle, text: &str) {
        self.0.push(text.to_owned());
    }
}

fn drawn(mut rig: Rig<'_>) -> Vec<String> {
    rig.draw();
    let _ = rig.interaction(Cursor::Unavailable);
    let mut texts = Texts::default();
    rig.operate(&mut texts);
    texts.0
}

fn main_window(app: &App, size: Size) -> Vec<String> {
    drawn(Rig::sized(view(app), size))
}

fn holds(texts: &[String], wanted: &str) -> bool {
    texts.iter().any(|text| text.contains(wanted))
}

/// Returns a cue of `kind` with every setting that its kind uses, so that the
/// views have something to show for each
fn cue_of(id: u32, kind: Kind, name: &str) -> Cue {
    let cue = Cue::new(CueId(id), id.to_string(), kind, name).build();
    Cue {
        file: match kind {
            Kind::Audio => "a.ogg",
            Kind::Video => "v.mp4",
            Kind::Picture => "p.png",
            _ => "",
        }
        .to_owned(),
        target: kind.has_target().then_some(CueId(1)),
        lights: [(InstrumentId(1), 50.0), (InstrumentId(2), 100.0)]
            .into_iter()
            .filter(|_| kind == Kind::Light)
            .collect(),
        destination: "127.0.0.1:3037".to_owned(),
        message: "/cue/1/start".to_owned(),
        notes: "Notes of the cue".to_owned(),
        ..cue
    }
}

/// Returns the interface of a show with one cue of every kind, whose files
/// have loaded, over two outputs and a patch of two instruments
fn every_kind() -> App {
    let cues = Kind::VARIANTS
        .iter()
        .zip(1..)
        .map(|(&kind, id)| cue_of(id, kind, &format!("{kind} cue")))
        .collect();
    let workspace = [
        Command::Patch(PatchEdit::Add),
        Command::Patch(PatchEdit::Add),
        Command::add_output(1, 1),
        loaded(1, "a.ogg", sound(10.0)),
        loaded(2, "v.mp4", sound(10.0)),
        loaded(3, "p.png", silent(0.0)),
    ]
    .into_iter()
    .fold(fresh(cues), Workspace::apply);
    App {
        workspace,
        selected: Some(CueId(1)),
        ..App::default()
    }
}

fn selecting(app: App, id: u32) -> App {
    App {
        selected: Some(CueId(id)),
        ..app
    }
}

fn applying(app: App, commands: impl IntoIterator<Item = Command>) -> App {
    App {
        workspace: commands.into_iter().fold(app.workspace, Workspace::apply),
        ..app
    }
}

/// Returns the show with the cues that are running at a half second
fn running(app: App) -> App {
    applying(
        app,
        [1, 2, 3, 13]
            .map(|id| Command::Start(CueId(id)))
            .into_iter()
            .chain([Command::Tick(0.5)]),
    )
}

/// Opens the search line with `text` typed, which the line tells does not
/// match when `missed`
fn searching(app: App, text: &str, missed: bool) -> App {
    let (mut app, _) = app.searching(false);
    app.search.iter_mut().for_each(|search| {
        search.text = text.to_owned();
        search.warned = missed;
    });
    app
}

/// Returns a show with a cue for each warning that the interface lists, over
/// the faults of an output and of a show file
fn warned() -> App {
    let cues = vec![
        cue_of(1, Kind::Audio, "No file"),
        cue_of(2, Kind::Fade, "No target"),
        cue_of(3, Kind::Light, "No instrument"),
        Cue {
            target: Some(CueId(99)),
            lights: BTreeMap::from([(InstrumentId(9), 50.0)]),
            file: "gone.ogg".to_owned(),
            sends: Some(BTreeMap::from([(OutputId(99), 0.0)])),
            ..cue_of(4, Kind::Audio, "Sends nowhere")
        },
        Cue {
            lights: BTreeMap::from([(InstrumentId(9), 50.0)]),
            ..cue_of(5, Kind::Light, "Unpatched instrument")
        },
        Cue {
            target: Some(CueId(5)),
            ..cue_of(6, Kind::Devamp, "Wrong target")
        },
    ];
    let workspace = [
        loaded(4, "gone.ogg", sound(10.0)),
        Command::Patch(PatchEdit::Add),
    ]
    .into_iter()
    .fold(fresh(cues), Workspace::apply);
    App {
        workspace,
        selected: Some(CueId(1)),
        problems: Problems {
            audio: vec![(OutputId(1), Fault::Missing("unplugged".to_owned()))],
            file: Some("could not read the show".to_owned()),
            ..Problems::default()
        },
        ..App::default()
    }
}

/// Returns a show of one cue of every kind named `name`
fn named(name: &str) -> App {
    let cues = Kind::VARIANTS
        .iter()
        .zip(1..)
        .map(|(&kind, id)| cue_of(id, kind, name))
        .collect();
    App {
        workspace: fresh(cues),
        selected: Some(CueId(1)),
        ..App::default()
    }
}

/// Returns the states that every size is tried on
fn states() -> Vec<App> {
    let outputs = App {
        outputs_shown: true,
        output: Some(OutputId(1)),
        ..every_kind()
    };
    vec![
        App::default(),
        every_kind(),
        applying(every_kind(), [Command::ShowMode(true)]),
        App {
            help: true,
            ..every_kind()
        },
        searching(every_kind(), "cue", false),
        searching(every_kind(), "zzz", true),
        App {
            hints: Some(Hints::after("s")),
            ..every_kind()
        },
        outputs,
        warned(),
        named(&"A very long name, which goes on and on. ".repeat(12)),
        named(&"x".repeat(400)),
        named("\u{6f22}\u{5b57}\u{306e}\u{540d}\u{524d}\n\tsecond line"),
        running(every_kind()),
        applying(running(every_kind()), [Command::Pause(true)]),
    ]
}

#[test]
fn the_main_window_draws_every_state_at_every_size() {
    states().iter().for_each(|app| {
        SIZES.iter().for_each(|&(width, height)| {
            main_window(app, Size::new(width, height));
        });
    });
}

#[test]
fn each_kind_of_cue_draws_selected_on_each_tab() {
    Kind::VARIANTS.iter().zip(1..).for_each(|(kind, id)| {
        Tab::VARIANTS.iter().for_each(|&tab| {
            let app = App {
                tab,
                ..selecting(every_kind(), id)
            };
            let texts = main_window(&app, USUAL);
            assert!(
                tab != Tab::Basics || holds(&texts, &format!("{kind} cue")),
                "the name of the {kind} cue shows in its fields"
            );
        });
    });
}

#[test]
fn each_warning_draws_selected_on_each_tab() {
    (1..=6).for_each(|id| {
        Tab::VARIANTS.iter().for_each(|&tab| {
            let app = App {
                tab,
                ..selecting(warned(), id)
            };
            main_window(&app, USUAL);
        });
    });
}

#[test]
fn show_mode_draws_each_kind_selected_on_each_tab() {
    let locked = || applying(every_kind(), [Command::ShowMode(true)]);
    (1..=Kind::VARIANTS.len() as u32).for_each(|id| {
        Tab::VARIANTS.iter().for_each(|&tab| {
            main_window(
                &App {
                    tab,
                    ..selecting(locked(), id)
                },
                USUAL,
            );
        });
    });
}

#[test]
fn a_search_shows_its_text_with_and_without_matches() {
    [("cue", false), ("zzz", true)]
        .iter()
        .for_each(|&(text, missed)| {
            let texts = main_window(&searching(every_kind(), text, missed), USUAL);
            assert!(holds(&texts, text), "the search line holds {text}");
        });
}

#[test]
fn the_outputs_draw_each_selected_at_every_size() {
    [OutputId(1), OutputId(2)].iter().for_each(|&output| {
        let app = App {
            outputs_shown: true,
            output: Some(output),
            ..every_kind()
        };
        SIZES.iter().for_each(|&(width, height)| {
            main_window(&app, Size::new(width, height));
        });
    });
}

#[test]
fn the_labels_of_hint_mode_draw_at_every_size() {
    SIZES.iter().for_each(|&(width, height)| {
        let labels = [
            ("sa", Point::new(4.0, 4.0)),
            ("sd", Point::new(width, height)),
        ];
        drawn(Rig::sized(
            hint::layer(labels.into_iter()),
            Size::new(width, height),
        ));
    });
}

#[test]
fn the_stage_window_draws_with_and_without_pictures_at_every_size() {
    let shown = [App::default(), every_kind(), running(every_kind())];
    shown.iter().for_each(|app| {
        SIZES.iter().for_each(|&(width, height)| {
            drawn(Rig::sized(stage::view(app), Size::new(width, height)));
        });
    });
}

#[test]
fn an_empty_show_draws_at_every_size() {
    SIZES.iter().for_each(|&(width, height)| {
        main_window(&App::default(), Size::new(width, height));
    });
}
