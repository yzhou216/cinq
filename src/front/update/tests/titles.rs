// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::{
    back::{Audio, Device, Lights, Network, Video},
    front::{
        Cinq,
        update::{Keeper, Stage, show::Show},
    },
};

/// Returns the interface with the show `app` holds and a stage window
fn cinq_of(app: App, stage: window::Id) -> Cinq {
    let (lights, light_reports) = Lights::open();
    Cinq {
        app: App {
            stage: Stage::in_window(stage),
            ..app
        },
        // No audio host is named cinq, so no device opens
        audio: Audio::open(&Device::by_id("cinq:none")),
        video: Video::default(),
        lights,
        light_reports,
        network: Network::open(),
        keeper: Keeper::new(None),
    }
}

#[test]
fn main_window_is_titled_by_the_show_and_marks_unsaved_changes() {
    let (main, stage) = (window::Id::unique(), window::Id::unique());
    let named = || App {
        show: Show::in_file("/shows/storm.cinq.toml"),
        ..show(Some(CueId(4)))
    };
    assert_eq!(
        cinq_of(named(), stage).title(main),
        "storm.cinq.toml - cinq"
    );
    let edited = after(named(), [Message::Delete(1)]);
    assert_eq!(
        cinq_of(edited, stage).title(main),
        "storm.cinq.toml (unsaved) - cinq"
    );
}

#[test]
fn show_without_a_file_is_untitled() {
    let (main, stage) = (window::Id::unique(), window::Id::unique());
    assert_eq!(cinq_of(show(None), stage).title(main), "untitled - cinq");
}

#[test]
fn stage_window_is_titled_stage_without_the_mark() {
    let (main, stage) = (window::Id::unique(), window::Id::unique());
    let named = || App {
        show: Show::in_file("/shows/storm.cinq.toml"),
        ..show(Some(CueId(1)))
    };
    let edited = after(named(), [Message::Delete(1)]);
    let cinq = cinq_of(edited, stage);
    assert_eq!(cinq.title(stage), "storm.cinq.toml stage - cinq");
    assert_eq!(cinq.title(main), "storm.cinq.toml (unsaved) - cinq");
}
