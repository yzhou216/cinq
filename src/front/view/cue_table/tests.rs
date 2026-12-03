// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod collapsed;
mod fitting;
mod groups;
mod output_failed;
mod send_failed;
mod speed;
mod state;

use iced::{Theme, widget::text};

use super::{Column, layout::Known};
use crate::{
    back::{Command, Cue, CueId, Edit, Kind, OutputId, Sends, Workspace},
    front::view::theme,
    testing::{fresh, loaded, sound},
};

fn show(sends: Option<Sends>) -> Workspace {
    let cue = Cue::new(CueId(1), "1", Kind::Audio, "Rain")
        .file("rain.ogg")
        .build();
    fresh(vec![cue])
        .apply(loaded(1, "rain.ogg", sound(10.0)))
        .apply(Command::add_output(1, 1))
        .apply(Command::Edit(CueId(1), Edit::Sends(sends)))
        .apply(Command::DeleteOutputs(vec![OutputId(2)]))
}

fn texts(workspace: &Workspace, column: Column) -> Vec<String> {
    let groups = workspace.lists()[0].groups();
    let known = Known::of(workspace);
    groups
        .list()
        .cues
        .iter()
        .map(|cue| column.text(workspace, &groups, &known, cue))
        .collect()
}

fn told<Style>(lines: Vec<(String, Style)>) -> Vec<String> {
    lines.into_iter().map(|(line, _)| line).collect()
}

fn yellow(style: impl Fn(&Theme) -> text::Style) -> bool {
    let theme = theme::modus_vivendi();
    style(&theme).color == text::warning(&theme).color
}

fn yellows<Style: Fn(&Theme) -> text::Style>(lines: Vec<(String, Style)>) -> Vec<(String, bool)> {
    lines
        .into_iter()
        .map(|(line, style)| (line, yellow(style)))
        .collect()
}
