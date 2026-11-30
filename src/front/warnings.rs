// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Count of the warnings that the sidebar lists and the status bar tells,
//! which the update takes as well, to know when the places of hints move

use super::{App, faults};

pub(super) fn warnings(app: &App) -> usize {
    cue_warnings(app)
        + faults::warnings(app).len()
        + app.problems.listed()
        + usize::from(app.stage.missing(&app.workspace))
        + app.config.problems.len()
}

/// Counts the warnings of the cues, where a cue with two of them counts
/// twice.  The problems come from lookups made once and the light cues meet
/// one set of the patch, since asking about each cue alone would look
/// through every cue or the whole patch for it.
fn cue_warnings(app: &App) -> usize {
    let workspace = &app.workspace;
    let patched = workspace.patched_ids();
    workspace.problems().count()
        + workspace.stranded().count()
        + workspace
            .cues()
            .filter(|cue| workspace.unlit_with(cue, &patched).is_some())
            .count()
}
