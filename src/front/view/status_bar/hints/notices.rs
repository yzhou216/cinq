// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the status bar tells before its keys: a remark, a field left
//! unapplied, the latest copy or cut, and the latest change to the show

use itertools::Itertools;

use super::{super::format, keys::Keys, menu_open};
use crate::{
    back::{Change, CueId, Turn},
    front::{
        App,
        keymap::Action,
        notice::{Notice, Words},
    },
};

/// Tells what a key remarked, why a field was left unapplied, or the latest
/// copy or cut, opening or saving, or change to the show told, whichever is
/// latest, and nothing while a menu is open, whose keys of picking and closing
/// come before any notice, since a notice outlasts every key when the bar is
/// short
pub(in crate::front::view::status_bar) fn told(app: &App) -> Option<Notice> {
    asked(app)
        .or_else(|| notice(app))
        .filter(|_| !menu_open(app))
}

/// Tells what the operator asked for or what went wrong, which comes before
/// the latest change to the show
pub(super) fn asked(app: &App) -> Option<Notice> {
    clipped(app)
        .or_else(|| app.notices.remark.map(Notice::plain))
        .or_else(|| app.notices.unapplied.as_deref().map(Notice::plain))
        .or_else(|| app.notices.told.clone())
}

/// Tells what the latest copy or cut took, with the key that pastes it and,
/// for a cut, the key that takes it back
pub(in crate::front::view::status_bar) fn clipped(app: &App) -> Option<Notice> {
    let clipped = app.notices.clipped.as_ref()?;
    let paste = Keys(app)
        .here(Action::PasteBelow, "paste")
        .filter(|_| app.editable());
    let undo = Keys(app)
        .here(Action::Undo, Action::Undo.name())
        .filter(|_| clipped.cut && app.workspace.undoable().is_some());
    Some(
        Notice::plain(clipped.told.as_str())
            .answered(paste.into_iter().chain(undo).map(|(_, hint)| hint)),
    )
}

/// Tells the latest change to the show, with the key that takes it back,
/// or that makes it again after an undo, while that key can act.  While the
/// outputs show, only a change to the outputs is told, since a notice about
/// cues that are out of sight would take the room of the keys of the outputs,
/// which notices outrank when the bar is short.
pub(in crate::front::view::status_bar) fn notice(app: &App) -> Option<Notice> {
    let workspace = &app.workspace;
    let (turn, change) = told_change(app)?;
    let told = format::change(workspace, change);
    let told = match (turn, change) {
        (Turn::Done, Change::Edited { cue, .. }) => stopping(app, told, &[*cue]),
        (Turn::Done, Change::Deleted { cues, .. }) => stopping(
            app,
            told,
            &cues.iter().map(|placed| placed.cue.id).collect_vec(),
        ),
        _ => told,
    };
    let facts = format::consequences_of(workspace, change);
    let turns = app.notices.turns;
    let (told, action, next) = match turn {
        Turn::Done => (told, Action::Undo, workspace.undoable()),
        Turn::Undone => (
            told.map_lead(|lead| format::turned("undid", turns, lead)),
            Action::Redo,
            workspace.redoable(),
        ),
        Turn::Redone => (
            told.map_lead(|lead| format::turned("redid", turns, lead)),
            Action::Undo,
            workspace.undoable(),
        ),
    };
    let told = told.map_lead(|lead| format::leading(facts, lead));
    // A text field keeps every key, so that no key takes the change back
    // there, while a closed list lets the keys of undo and redo act
    next.map(|_| match Keys(app).here(action, action.name()) {
        Some((_, hint)) => Notice::new(told).answered([hint]),
        None => Notice::new(told),
    })
}

/// Tells after `told`, the notice of a change to `cues`, which of them the
/// change stopped
fn stopping(app: &App, told: Words, cues: &[CueId]) -> Words {
    let stopped = app
        .notices
        .stopped
        .iter()
        .filter(|cue| cues.contains(cue))
        .count();
    told.then(format::stopping(cues.len(), stopped))
}

/// Returns the latest change to the show that the bar tells, which is only a
/// change to the outputs while the outputs show
fn told_change(app: &App) -> Option<(Turn, &Change)> {
    app.workspace.latest_change().filter(|(_, change)| {
        !app.navigation.outputs_shown() || matches!(change, Change::Outputs { .. })
    })
}

/// Returns whether what [`told`] tells is of a cue gone silent, which the
/// operator cannot hear, so that it outlasts what Enter does.  A notice that
/// an undo took back is not, as it brings the sound back.  This reads what the
/// notice is of, never its words, which hold the names of cues and outputs.
pub(in crate::front::view::status_bar) fn silent(app: &App) -> bool {
    let asked = app.notices.clipped.as_ref().map(|clipped| clipped.silent);
    let other = (app.notices.remark.is_some()
        || app.notices.unapplied.is_some()
        || app.notices.told.is_some())
    .then_some(false);
    !menu_open(app)
        && asked.or(other).unwrap_or_else(|| {
            told_change(app).is_some_and(|(turn, change)| {
                turn != Turn::Undone && format::silences(&app.workspace, change)
            })
        })
}
