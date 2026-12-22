// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sources of the warning lines, from failing outputs to unlit cues

use std::fmt::Display;

use iced::widget::text;

use super::{
    super::super::{
        devices::named,
        faults::{self, Warning},
        format,
    },
    Line,
};
use crate::{
    back::{Cue, one_line},
    front::{App, Message},
};

/// Returns every line of the list in its order, lazily, so that `limited`
/// keeps the first few and counts the rest without a widget for any of them
pub(in super::super) fn lines(app: &App) -> impl Iterator<Item = Line> + '_ {
    outputs_failing(app)
        .chain(network(app))
        .chain(warned(app))
        .chain(cues(app))
}

fn outputs_failing(app: &App) -> impl Iterator<Item = Line> + '_ {
    faults::warnings(app).into_iter().map(|warning| {
        let told = match &warning {
            Warning::Device {
                device,
                fault,
                outputs: affected,
            } => {
                let state = fault.state().to_lowercase();
                let reason = fault
                    .reason()
                    .map(|reason| format!(": {reason}"))
                    .unwrap_or_default();
                let count = format::count(affected.len(), "output");
                format!("{}: {state} ({count}){reason}", named(app, device))
            }
            Warning::Channels { output, fault } => {
                format!(
                    "{}: {}",
                    one_line(&output.name),
                    fault.state().to_lowercase()
                )
            }
        };
        Line::Press(told, Message::InspectOutput(warning.output()))
    })
}

fn network(app: &App) -> impl Iterator<Item = Line> + '_ {
    let problems = &app.problems;
    let cues = problems.network.iter().filter_map(|(id, problem)| {
        let cue = app.workspace.cue(*id)?;
        Some(about(cue, problem))
    });
    let dangers = problems
        .light
        .iter()
        .map(|problem| format!("Light output: {problem}"))
        .chain(problems.osc.iter().cloned())
        .chain(
            problems
                .crashed
                .iter()
                .map(|worker| format!("{}: internal error", capitalized(&worker.to_string()))),
        )
        .map(|told| Line::Plain(told, text::danger));
    cues.chain(dangers)
}

fn warned(app: &App) -> impl Iterator<Item = Line> + '_ {
    let problems = &app.problems;
    let stage = app
        .stage
        .missing(&app.workspace)
        .then(|| "Stage window closed".to_owned());
    stage
        .into_iter()
        .chain(
            [&problems.file, &problems.keep, &problems.device]
                .into_iter()
                .flatten()
                .cloned(),
        )
        // Latest ignored OSC command alone, whatever the flood
        .chain(problems.osc_ignored.iter().cloned())
        .chain(app.config.warnings())
        .map(|told| Line::Plain(told, text::warning))
}

fn cues(app: &App) -> impl Iterator<Item = Line> + '_ {
    let workspace = &app.workspace;
    let problems = workspace
        .problems()
        .map(|(cue, problem)| about(cue, problem));
    let stranded = workspace
        .stranded()
        .map(|cue| about(cue, "sends to no output"));
    let unlit = workspace.unlit_cues().map(|(cue, unlit)| about(cue, unlit));
    problems.chain(stranded).chain(unlit)
}

/// Returns a line that selects `cue` when pressed, and tells what is wrong
/// with it
fn about(cue: &Cue, wrong: impl Display) -> Line {
    Line::Press(format!("{cue}: {wrong}"), Message::Select(cue.id))
}

/// Returns `name` with its first letter in upper case
fn capitalized(name: &str) -> String {
    let mut letters = name.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}
