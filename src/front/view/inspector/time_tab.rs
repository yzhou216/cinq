// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Time & Loops tab: its fields and what it says of a cue with no file

use iced::{Element, widget::text};

use super::{super::check, Field, forms};
use crate::{
    back::{Cue, Edit, Kind},
    front::{App, Message},
};

/// Fields of the Time & Loops tab: the clip with its length, and the loop
/// within the clip
pub(super) const TIME: [&[Field]; 2] = [
    &[Field::Start, Field::End, Field::Duration],
    &[Field::LoopStart, Field::LoopEnd],
];

/// Returns what the Time & Loops tab says of a cue that plays no file, with
/// the place of the fade time of a light cue
pub(super) fn no_file(kind: Kind) -> String {
    match kind {
        kind @ (Kind::Light | Kind::Fade) => {
            format!("{kind} cues play no file; the Duration on the Basics tab is the fade time")
        }
        Kind::Wait => {
            "Wait cues play no file; the Duration on the Basics tab is how long they wait"
                .to_owned()
        }
        kind => format!("{kind} cues play no file"),
    }
}

pub(super) fn time<'a>(app: &'a App, cue: &'a Cue) -> Element<'a, Message> {
    match cue.kind {
        Kind::Picture => {
            return text("Picture cues show their file until something stops them").into();
        }
        kind if !kind.plays_file() => return text(no_file(kind)).into(),
        _ => {}
    }
    let id = cue.id;
    let looping = move || {
        Some(check(
            "Loop until stopped or devamped",
            cue.looping,
            app.editable()
                .then_some(move |looping| Message::Edit(id, Edit::Loop(looping))),
            &app.config.keymap,
        ))
    };
    forms(app, cue, TIME, [1, 1], looping)
}
