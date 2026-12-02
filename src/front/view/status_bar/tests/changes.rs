// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod fitting;
mod silence;
mod telling;
mod warnings;

use unicode_width::UnicodeWidthStr;

use super::{
    super::{
        hints::notices::{notice, silent},
        hints_in, name,
    },
    cancel::COLUMNS,
    clipping, opened,
};
use crate::{
    back::{
        Command, Cue, CueId, Edit, Kind, Media, OutputEdit, OutputId, Sends, Workspace, fresh,
        loaded,
    },
    front::{App, app::Notices, format},
};

/// Returns a show of one cue that plays a file, which failed to load so that
/// the status carries a warning, with a second output
fn rain() -> Workspace {
    let cue = Cue::new(CueId(1), "1", Kind::Audio, "Rain")
        .file("rain.ogg")
        .build();
    fresh(vec![cue])
        .apply(loaded(1, "rain.ogg", Media::Failed("gone".to_owned())))
        .apply(Command::add_output(1, 1))
}

fn rename(id: u32, name: &str) -> Command {
    Command::EditOutput(OutputId(id), OutputEdit::Name(name.to_owned()))
}

fn edited(edit: Edit) -> Option<String> {
    notice(&App {
        workspace: rain().apply(Command::Edit(CueId(1), edit)),
        ..App::default()
    })
}

/// Returns the hints beside the status of the app that shows `workspace`,
/// which `room` columns hold
fn told(workspace: Workspace, room: usize) -> String {
    let app = App {
        workspace,
        ..App::default()
    };
    name::shown(&app, room).1
}
