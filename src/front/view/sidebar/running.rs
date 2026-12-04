// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry of a running cue in the sidebar

use iced::{
    Element, Fill,
    widget::{button::DEFAULT_PADDING, column, progress_bar, row, text, text::Wrapping},
};
use unicode_width::UnicodeWidthStr;

use super::super::{SPACING, button, char_width, format, widget::shortened};
use crate::{
    back::{Active, Cue, IdMap, Kind, Phase},
    front::Message,
};

/// Sets off the parts of how a cue runs
const SEPARATOR: &str = ", ";

/// Thin enough that several running cues fit in the sidebar at once
const BAR: f32 = 10.0;

/// Returns the name of a running cue and how it runs, each cut to its room
/// at the end, so that an entry keeps its three lines as a fade starts, and
/// the time left, a pause, and the level, which come first, outlast the words
/// after them.  The name leaves room for the Stop button.  A cue that is
/// `silent`, as every output it sends to fails, says so in place of how it
/// runs, as does a cue that is `idle`, which acts on a target that is not
/// playing.
pub(super) fn entry(
    active: &Active,
    cue: &Cue,
    target: Option<&Cue>,
    columns: usize,
    silent: bool,
    idle: bool,
) -> (String, String) {
    let stop = (4.0 + (2.0 * DEFAULT_PADDING.left + SPACING) / char_width()).ceil();
    let how = if silent {
        shortened("silent: output failed", columns)
    } else if idle {
        shortened("target not playing", columns)
    } else {
        fit(
            &with_target(format::activity(active, cue), cue, target, columns),
            columns,
        )
    };
    (
        shortened(&cue.to_string(), columns.saturating_sub(stop as usize)),
        how,
    )
}

/// Returns the longest run of leading `parts` that fits whole in `columns`,
/// told with commas, so that a cut never leaves half a level.  The first
/// part, the time left, is cut at its end when it alone is too wide.
fn fit(parts: &[String], columns: usize) -> String {
    let told = |count: usize| parts[..count].join(SEPARATOR);
    (1..=parts.len())
        .rev()
        .map(told)
        .find(|told| told.width() <= columns)
        .unwrap_or_else(|| shortened(&told(parts.len()), columns))
}

pub(super) fn active_cue<'a>(
    active: &Active,
    cue: &Cue,
    target: Option<&Cue>,
    columns: usize,
    silent: bool,
    idle: bool,
) -> Element<'a, Message> {
    let (name, how) = entry(active, cue, target, columns, silent, idle);
    column![
        row![
            text(name).width(Fill).wrapping(Wrapping::None),
            button("Stop").on_press(Message::Stop(cue.id)),
        ]
        .spacing(SPACING),
        progress_bar(0.0..=1.0, active.progress()).girth(BAR),
        text(how)
            .wrapping(Wrapping::None)
            .style(if active.paused || silent || idle {
                text::warning
            } else {
                text::success
            }),
    ]
    .spacing(SPACING / 2.0)
    .into()
}

/// Returns `how` with the cue that a fade or devamp cue acts on, named as the
/// cue table names a target, so that two running fades tell apart.  The
/// words are left out when they would not fit whole in `columns`, as a cut
/// name would name no cue.
fn with_target(how: Vec<String>, cue: &Cue, target: Option<&Cue>, columns: usize) -> Vec<String> {
    let verb = match cue.kind {
        Kind::Fade => "fades",
        Kind::Devamp => "devamps",
        _ => return how,
    };
    target
        .map(|target| {
            how.iter()
                .cloned()
                .chain([format!("{verb} {}", format::number(target))])
                .collect::<Vec<_>>()
        })
        .filter(|parts| parts.join(SEPARATOR).width() <= columns)
        .unwrap_or(how)
}

/// Returns whether a fade or devamp cue that is under way acts on a target
/// that is not playing, which both leave alone, so that the cue runs its
/// time out and changes nothing.  The `running` cues are those that play.
pub(super) fn idle(active: &Active, cue: &Cue, target: Option<&Cue>, running: &IdMap<()>) -> bool {
    matches!(cue.kind, Kind::Fade | Kind::Devamp)
        && matches!(active.phase(), Phase::Running { .. })
        && target.is_some_and(|target| !running.contains_key(&target.id))
}
