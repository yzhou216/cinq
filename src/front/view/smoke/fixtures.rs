// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shows, with their cues, selections, and searches, that the smoke tests of
//! the views build

use std::collections::BTreeMap;

use strum::VariantArray;

use crate::{
    back::{Command, Cue, CueId, Fault, InstrumentId, Kind, OutputId, PatchEdit, Workspace},
    front::{
        App, Direction, Problems,
        app::{Hints, Navigation},
    },
    testing::{fresh, loaded, silent, sound},
};

/// Returns a cue of `kind` with every setting that its kind uses, so that the
/// views have something to show for each
pub(super) fn cue_of(id: u32, kind: Kind, name: &str) -> Cue {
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
pub(super) fn every_kind() -> App {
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
        navigation: Navigation::default().with_selected(Some(CueId(1))),
        ..App::default()
    }
}

pub(super) fn selecting(app: App, id: u32) -> App {
    app.navigating(|navigation| navigation.with_selected(Some(CueId(id))))
}

pub(super) fn applying(app: App, commands: impl IntoIterator<Item = Command>) -> App {
    App {
        workspace: commands.into_iter().fold(app.workspace, Workspace::apply),
        ..app
    }
}

/// Returns the show with the cues that are running at a half second
pub(super) fn running(app: App) -> App {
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
pub(super) fn searching(app: App, text: &str, missed: bool) -> App {
    let (app, _) = app.searching(Direction::Forward);
    app.typing_changed(|typing| {
        typing.with_search_changed(|mut search| {
            search.text = text.to_owned();
            search.warned = missed;
            search
        })
    })
}

/// Returns a show with a cue for each warning that the interface lists, over
/// the faults of an output and of a show file
pub(super) fn warned() -> App {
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
        navigation: Navigation::default().with_selected(Some(CueId(1))),
        problems: Problems {
            audio: vec![(OutputId(1), Fault::Missing("unplugged".to_owned()))],
            file: Some("could not read the show".to_owned()),
            ..Problems::default()
        },
        ..App::default()
    }
}

pub(super) fn named(name: &str) -> App {
    let cues = Kind::VARIANTS
        .iter()
        .zip(1..)
        .map(|(&kind, id)| cue_of(id, kind, name))
        .collect();
    App {
        workspace: fresh(cues),
        navigation: Navigation::default().with_selected(Some(CueId(1))),
        ..App::default()
    }
}

pub(super) fn states() -> Vec<App> {
    let outputs = every_kind().navigating(|navigation| {
        navigation
            .with_outputs_shown(true)
            .with_output(Some(OutputId(1)))
    });
    vec![
        App::default(),
        every_kind(),
        applying(every_kind(), [Command::ShowMode(true)]),
        every_kind().typing_changed(|typing| typing.with_help(true)),
        searching(every_kind(), "cue", false),
        searching(every_kind(), "zzz", true),
        every_kind().typing_changed(|typing| typing.with_hints(Some(Hints::after("s")))),
        outputs,
        warned(),
        named(&"A very long name, which goes on and on. ".repeat(12)),
        named(&"x".repeat(400)),
        named("\u{6f22}\u{5b57}\u{306e}\u{540d}\u{524d}\n\tsecond line"),
        running(every_kind()),
        applying(running(every_kind()), [Command::Pause(true)]),
    ]
}
