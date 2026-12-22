// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use super::{operators::rows, *};
use crate::{
    back::{Cue, Kind},
    front::update::chooser::{Chooser, Purpose},
};

/// Returns a show of one cue of each kind that a file chooser serves, as
/// the cues 1 to 3, with cue 1 selected
fn files() -> App {
    let cue = |id: u32, kind: Kind| Cue::new(CueId(id), id.to_string(), kind, "").build();
    one_list(
        vec![
            cue(1, Kind::Audio),
            cue(2, Kind::Video),
            cue(3, Kind::Picture),
        ],
        Some(CueId(1)),
    )
}

/// Returns the state after `message`, along with the chooser that it asks
/// for, which the state gives up as the update does when it opens one
pub(super) fn asked(app: App, message: Message) -> (App, Option<Chooser>) {
    app.handled(message).0.without_chooser()
}

#[test]
fn the_chooser_opens_for_a_cue_of_every_kind_and_holds_the_keyboard() {
    [
        (1, "Choose sound file", "Sound files"),
        (2, "Choose video file", "Video files"),
        (3, "Choose picture file", "Picture files"),
    ]
    .into_iter()
    .for_each(|(id, title, filter)| {
        let (app, chooser) = asked(files(), Message::ChooseFile(CueId(id)));
        let chooser = chooser.expect("a cue of each kind has a chooser");
        assert!(app.choosing, "cue {id}");
        assert_eq!(chooser.title, title);
        let filters = chooser.filters.iter().map(|filter| filter.name);
        assert!(filters.eq([filter, "All files"]), "cue {id}");
        let cue = CueId(id);
        let show = app.show.id();
        assert_eq!(chooser.purpose, Purpose::Cue { show, cue });
        let (_, again) = asked(app, Message::ChooseFile(cue));
        assert_eq!(again, None, "cue {id}");
    });
}

#[test]
fn the_chooser_offers_endings_in_either_case_from_the_directory_of_the_file() {
    let cue = Cue::new(CueId(1), "1", Kind::Audio, "")
        .file("sounds/rain.flac")
        .build();
    let app = one_list(vec![cue], Some(CueId(1)));
    let (_, chooser) = asked(app, Message::ChooseFile(CueId(1)));
    let chooser = chooser.expect("an audio cue has a chooser");
    let sounds = [
        "flac", "FLAC", "m4a", "M4A", "mp3", "MP3", "ogg", "OGG", "wav", "WAV",
    ];
    assert_eq!(chooser.filters[0].endings, sounds);
    assert_eq!(chooser.filters[1].endings, ["*"]);
    assert_eq!(chooser.directory, Some(PathBuf::from("sounds")));
}

#[test]
fn a_cue_that_is_gone_closes_the_chooser_at_once() {
    let (app, task) = files().handled(Message::ChooseFile(CueId(9)));
    assert!(app.choosing && app.chooser.is_none() && task.units() > 0);
    let (closed, _) = app.handled(Message::ChooserClosed);
    assert!(!closed.choosing);
}

#[test]
fn moving_deleting_and_indenting_need_a_selection() {
    let none = || one_list(files().current().cues.clone(), None);
    [
        Message::Move(1),
        Message::Delete(2),
        Message::Indent(1),
        Message::Outdent(1),
    ]
    .into_iter()
    .for_each(|message| {
        let app = after(none(), [message.clone()]);
        assert_eq!(rows(&app), [1, 2, 3], "{message:?}");
        assert_eq!(app.navigation.selected(), None, "{message:?}");
    });
}
