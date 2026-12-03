// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a change to the show says of itself, as the status bar tells undo and redo

use std::cmp::Ordering;

mod edit;
mod patch;

use super::{consequences, number, of_cues, short, the_output};
use crate::{
    back::{Change, CueId, Output, OutputId, Workspace, output_moved_between},
    front::notice::Words,
};

/// Describes a change to the show in few words, starting in lower case, as
/// the status bar tells what undo or redo acts on
pub fn change(workspace: &Workspace, change: &Change) -> Words {
    let named = |id| workspace.cue(id).map_or_else(String::new, number);
    match change {
        Change::Added { cues, .. } => {
            let told = of_cues("added", cues.iter().map(|placed| &placed.cue));
            // Every cue of one add takes the same depth
            match cues.first() {
                Some(placed) if placed.cue.depth > 0 => told.then(" in a group"),
                _ => told,
            }
        }
        Change::Pasted { cues, .. } => of_cues("pasted", cues.iter().map(|placed| &placed.cue)),
        Change::Deleted { cues, cut, .. } => of_cues(
            if *cut { "cut" } else { "deleted" },
            cues.iter().map(|placed| &placed.cue),
        ),
        Change::Moved { cue, .. } => Words::naming("moved", &named(*cue)),
        Change::Regrouped {
            cues,
            moved: true,
            before,
            after,
            ..
        } => cues.first().map_or_else(Words::default, |&cue| {
            moved_across(
                &named(cue),
                Change::depth_in(after, cue).cmp(&Change::depth_in(before, cue)),
            )
        }),
        Change::Regrouped { cues, deeper, .. } => regrouped(&named, cues, *deeper),
        Change::Edited { cue, redo, .. } => edit::edited(&named(*cue), redo),
        Change::Standby(standby) => match standby.after.and_then(|id| workspace.cue(id)) {
            Some(cue) => Words::naming("moved standby to", &number(cue)),
            None => Words::plain("moved standby past the end"),
        },
        Change::Patched {
            edit,
            before,
            after,
        } => Words::plain(patch::patched(edit, before, after)),
        Change::Restored { .. } => Words::plain("brought back the unsaved changes"),
        Change::Outputs {
            before,
            after,
            cut,
            pasted,
            anchor,
            ..
        } => Words::plain(outputs(workspace, before, after, (*cut, *pasted), *anchor)),
    }
}

/// Describes a change to the outputs by what differs between them before
/// and after it, leaving the words that name an output as one where the
/// change did something to the cues, which [`consequences()`] tells first
fn outputs(
    workspace: &Workspace,
    before: &[Output],
    after: &[Output],
    (cut, pasted): (bool, bool),
    selected: Option<OutputId>,
) -> String {
    let terse = consequences(workspace, before, after).is_some();
    let the = |name: &str| the_output(name, terse);
    let removed = if cut { "cut" } else { "deleted" };
    let added = if pasted { "pasted" } else { "added" };
    let moved = || {
        output_moved_between(before, after, selected).map(|now| format!("moved {}", the(&now.name)))
    };
    match (
        missing(after, before).as_slice(),
        missing(before, after).as_slice(),
    ) {
        ([output], []) => Some(format!("{added} {}", the(&output.name))),
        ([], [output]) => Some(format!("{removed} {}", the(&output.name))),
        (put, []) if !put.is_empty() => Some(format!("{added} {} outputs", put.len())),
        ([], gone) if !gone.is_empty() => Some(format!("{removed} {} outputs", gone.len())),
        (put, deleted) if !put.is_empty() || !deleted.is_empty() => {
            Some("changed the outputs".to_owned())
        }
        _ => edited_output(before, after).or_else(moved),
    }
    .unwrap_or_else(|| "changed the outputs".to_owned())
}

/// Describes the first output that kept its ID from `before` to `after` and
/// differs in one setting, which is none where every such output is the same
fn edited_output(before: &[Output], after: &[Output]) -> Option<String> {
    before.iter().find_map(|was| {
        let now = after.iter().find(|now| now.id == was.id)?;
        let name = &short(&now.name);
        if was.name != now.name {
            Some(format!("renamed {} to {name}", short(&was.name)))
        } else if was.device != now.device {
            Some(format!("changed the device of {name}"))
        } else if was.channels != now.channels {
            Some(format!("changed the channels of {name}"))
        } else if was.new_cues != now.new_cues {
            Some(format!("changed what new cues send to {name}"))
        } else {
            None
        }
    })
}

fn missing<'a>(from: &'a [Output], of: &[Output]) -> Vec<&'a Output> {
    from.iter()
        .filter(|output| of.iter().all(|other| other.id != output.id))
        .collect()
}

/// Tells that the cue numbered `number` moved, and whether it went into a
/// group or out of one by how its depth `compared` after the move
fn moved_across(number: &str, compared: Ordering) -> Words {
    let moved = Words::naming("moved", number);
    match compared {
        Ordering::Greater => moved.then(" into a group"),
        Ordering::Less => moved.then(" out of a group"),
        Ordering::Equal => moved,
    }
}

/// Tells that `cues` went `deeper` into groups or out of them, by the number
/// of the cue, or else by how many cues
fn regrouped(named: &dyn Fn(CueId) -> String, cues: &[CueId], deeper: bool) -> Words {
    let way = if deeper { "into" } else { "out of" };
    match cues {
        [cue] => Words::naming("moved", &named(*cue)).then(format!(" {way} a group")),
        cues => Words::plain(format!("moved {} cues {way} groups", cues.len())),
    }
}
