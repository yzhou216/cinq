// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Input that a field shows for a cue, and the boxes that stand in for one

use iced::{Element, Fill};
use strum::VariantArray;

use super::{super::locked::locked, Field};
use crate::{
    back::{Advance, Cue, Edit},
    front::{
        App, Message, Setting,
        view::{dropdown, format},
    },
};

impl Field {
    /// Returns the input for this field, or its value in a box that the
    /// keyboard skips where the show cannot be edited or the cue ignores it
    pub(in super::super) fn input<'a>(self, app: &'a App, cue: &'a Cue) -> Element<'a, Message> {
        let inside = app.current().group_of(cue.id).is_some();
        let ignored = self.ignored(cue, inside);
        let field =
            |value: &str, edit: fn(String) -> Edit| self.entry(app, cue, ignored, value, edit);
        match self {
            Field::Number => field(&cue.number, Edit::Number),
            Field::Name => field(&cue.name, Edit::Name),
            Field::Target => self.target(app, cue, ignored),
            Field::Notes => field(&cue.notes, Edit::Notes),
            Field::PreWait => field(cue.pre_wait.text(), |text| Edit::PreWait(text.into())),
            Field::Duration if cue.kind.has_duration() => {
                field(cue.duration.text(), |text| Edit::Duration(text.into()))
            }
            Field::Duration => shown(&format::action(
                &app.workspace,
                &app.current().groups(),
                cue,
            )),
            Field::PostWait => field(cue.post_wait.text(), |text| Edit::PostWait(text.into())),
            Field::Then if app.editable() && !inside => advance(app, cue),
            Field::Then => locked(&then_text(cue, inside), "", ignored, Fill),
            Field::Start => field(cue.start.text(), |text| Edit::Start(text.into())),
            Field::End => field(cue.end.text(), |text| Edit::End(text.into())),
            Field::LoopStart => field(cue.loop_start.text(), |text| Edit::LoopStart(text.into())),
            Field::LoopEnd => field(cue.loop_end.text(), |text| Edit::LoopEnd(text.into())),
            Field::Osc => field(&cue.message, Edit::Message),
        }
    }
}

/// Returns the list that picks what happens once the cue has run
fn advance<'a>(app: &'a App, cue: &Cue) -> Element<'a, Message> {
    let id = cue.id;
    dropdown(
        Advance::VARIANTS,
        Some(cue.advance),
        move |advance| Message::Edit(id, Edit::Advance(advance)),
        &app.config.keymap,
    )
    .into()
}

/// Returns the Then value that a locked box shows.  A cue in a group goes on
/// to no cue, so the box gives only the reason, which the narrow column
/// would otherwise cut after a long value such as `auto-continue`.
pub(super) fn then_text(cue: &Cue, inside: bool) -> String {
    if inside {
        String::new()
    } else {
        cue.advance.to_string()
    }
}

/// Shows a value in a box that the keyboard skips, so it lines up with
/// editable ones
pub(super) fn shown<'a>(value: &str) -> Element<'a, Message> {
    locked(value, "", None, Fill)
}

/// Returns the path that the File field of `cue` shows: what was typed into
/// it while the typing waits for the field to be left, or else the file
pub(super) fn typed_file(app: &App, cue: &Cue) -> String {
    match app.typing.typed() {
        Some((Setting::File(typed), text)) if *typed == cue.id => text.clone(),
        _ => cue.file.clone(),
    }
}
