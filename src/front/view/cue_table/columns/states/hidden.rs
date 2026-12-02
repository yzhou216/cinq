// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a collapsed group tells of the cues that it hides

use iced::{Theme, widget::text};
use itertools::Itertools;

use super::{Line, Look, lines};
use crate::{
    back::{Active, Cue, Groups, Kind, Problem, Workspace},
    front::view::format,
};

/// Returns the lines that the cue list shows for `cue`: [`lines`] and, below
/// them, the runs and warnings that a collapsed group hides.  The `look`
/// needs no hidden problem, which the function finds.
pub(in crate::front::view::cue_table) fn shown_lines(
    workspace: &Workspace,
    groups: &Groups,
    cue: &Cue,
    look: Look,
) -> Vec<Line> {
    let look = look
        .with_hidden(hidden_problem(workspace, groups, cue))
        .with_groups(groups);
    lines(workspace, cue, look)
        .into_iter()
        .chain(hidden_runs(workspace, groups, cue, look))
        .chain(hidden_warnings(workspace, groups, cue, look))
        .collect()
}

/// Returns the yellow warnings that the cues of the collapsed group `cue`
/// would tell, each once, so that folding the group hides neither a silent
/// cue nor a light that sets nothing.  A cue with a problem is told by the
/// problem instead.
fn hidden_warnings(workspace: &Workspace, groups: &Groups, cue: &Cue, look: Look) -> Vec<Line> {
    const WARNINGS: [&str; 5] = [
        "OUTPUT FAILED",
        "SEND FAILED",
        "NO OUTPUT",
        "NO LEVELS",
        "UNPATCHED",
    ];
    let member_look = Look {
        patched: look.patched,
        running: look.running,
        ..Look::default()
    }
    .with_failing(look.failing)
    .with_unreached(look.unreached)
    .with_groups(groups);
    hidden(groups, cue)
        .iter()
        .filter(|member| {
            member.kind != Kind::Group && workspace.problem_in(groups, member).is_none()
        })
        .flat_map(|member| lines(workspace, member, member_look))
        .filter(|(told, _)| WARNINGS.contains(&told.as_str()))
        .unique_by(|(told, _)| told.clone())
        .collect()
}

/// Returns the lines that count the cues of the collapsed group `cue` that
/// run, the paused ones first in yellow, so that folding the group hides no
/// sound or picture that plays.  A group that runs itself tells its own state
/// instead.
fn hidden_runs(workspace: &Workspace, groups: &Groups, cue: &Cue, look: Look) -> Vec<Line> {
    let members = if look.active_of(workspace, cue.id).is_none() {
        hidden(groups, cue)
    } else {
        &[]
    };
    let (paused, running): (Vec<&Active>, Vec<&Active>) = members
        .iter()
        .filter(|member| member.kind != Kind::Group)
        .filter_map(|member| look.active_of(workspace, member.id))
        .partition(|active| active.paused);
    [
        (paused.len(), "paused", text::warning as fn(&Theme) -> _),
        (running.len(), "running", text::success),
    ]
    .into_iter()
    .filter(|&(count, ..)| count > 0)
    .map(|(count, word, style)| (format!("{count} {word}"), style))
    .collect()
}

/// Returns the problem of the first cue that the collapsed group `cue` hides
/// which has one
pub(in crate::front::view::cue_table) fn hidden_problem<'a>(
    workspace: &Workspace,
    groups: &Groups<'a>,
    cue: &Cue,
) -> Option<Problem<'a>> {
    hidden(groups, cue)
        .iter()
        .find_map(|member| workspace.problem_in(groups, member))
}

/// Returns the cues that the collapsed group `cue` hides
fn hidden<'a>(groups: &Groups<'a>, cue: &Cue) -> &'a [Cue] {
    if cue.kind == Kind::Group && cue.collapsed {
        groups.members(cue.id)
    } else {
        &[]
    }
}

/// Returns how many cues the collapsed group `cue` hides, as ` (10 cues)`
/// for the end of its name, which a list with no room for the Target column,
/// where the count belongs, shows
pub(in crate::front::view::cue_table) fn counted(
    workspace: &Workspace,
    groups: &Groups,
    cue: &Cue,
) -> Option<String> {
    (cue.kind == Kind::Group && cue.collapsed)
        .then(|| format!(" ({})", format::target(workspace, groups, cue)))
}
