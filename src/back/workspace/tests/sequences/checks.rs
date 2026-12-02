// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    collections::HashSet,
    panic::{AssertUnwindSafe, catch_unwind},
};

use super::super::*;

macro_rules! ensure {
    ($test:expr, $($what:tt)+) => {
        if !$test {
            return Err(format!($($what)+));
        }
    };
}
pub(super) use ensure;

/// Applies a command, telling a panic as a failure
pub(super) fn step(workspace: Workspace, command: &Command) -> Result<Workspace, String> {
    catch_unwind(AssertUnwindSafe(|| workspace.apply(command.clone())))
        .map_err(|_| "a panic in apply".to_owned())
}

/// Returns the lines that two texts do not share, to tell how they differ
pub(super) fn differ(from: &str, to: &str) -> String {
    let (old, new): (HashSet<&str>, HashSet<&str>) = (from.lines().collect(), to.lines().collect());
    let only = |sign: &str, lines: &str, other: &HashSet<&str>| {
        lines
            .lines()
            .filter(|line| !other.contains(line))
            .map(|line| format!("\n{sign} {line}"))
            .collect::<String>()
    };
    only("-", from, &new) + &only("+", to, &old)
}

/// Checks what must hold of the show after any command
pub(super) fn show(workspace: &Workspace) -> Result<(), String> {
    let all: Vec<CueId> = workspace.cues().map(|cue| cue.id).collect();
    let distinct: HashSet<&CueId> = all.iter().collect();
    ensure!(distinct.len() == all.len(), "two cues share an identity");
    let problems: HashSet<CueId> = workspace.problems().map(|(cue, _)| cue.id).collect();
    workspace.lists().iter().try_for_each(|list| {
        ensure!(
            list.standby.is_none_or(|id| list.position(id).is_some()),
            "standby names a cue that is not in its list"
        );
        let groups = list.groups();
        let ends: Vec<usize> = (0..list.cues.len())
            .map(|row| groups.extent(row).end)
            .collect();
        list.cues.iter().enumerate().try_for_each(|(row, cue)| {
            ensure!(ends[row] > row, "empty extent at row {row}");
            let parent = groups.group_of(cue.id);
            let above = parent.and_then(|group| groups.position(group.id));
            ensure!(
                parent.is_none_or(|group| group.kind == Kind::Group)
                    && above.is_none_or(|above| above < row && ends[row] <= ends[above]),
                "the extent of row {row} leaves the group that holds it"
            );
            Ok(())
        })?;
        list.cues
            .iter()
            .filter(|cue| cue.kind.has_target())
            .try_for_each(|cue| {
                let named = cue.target.is_some_and(|id| distinct.contains(&id));
                ensure!(
                    named || problems.contains(&cue.id),
                    "target of cue {} is gone and reads as no problem",
                    cue.id.0
                );
                Ok(())
            })
    })?;
    // A group whose cues left it ends at the next tick, which no edit waits for
    let ticked = workspace.clone().apply(Command::Tick(0.0));
    catch_unwind(AssertUnwindSafe(|| {
        super::super::invariants::check_state(&ticked, "after a tick");
    }))
    .map_err(|payload| {
        let said = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied());
        format!("a run is inconsistent: {}", said.unwrap_or("no message"))
    })
}

/// Returns the text of the show without which groups are collapsed, which
/// no change records and undo leaves as it is
pub(super) fn kept(workspace: &Workspace) -> String {
    shown(workspace)
        .lines()
        .filter(|line| !line.starts_with("collapsed"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Checks that undo right after a change to the cues takes it back and redo
/// makes it again, as the text `before` and the show `after` it hold
pub(super) fn reverts(before: &str, after: &Workspace, command: &Command) -> Result<(), String> {
    let changes = matches!(
        command,
        Command::Add { .. }
            | Command::Paste { .. }
            | Command::Delete(_)
            | Command::Cut(_)
            | Command::Indent(_)
            | Command::Outdent(_)
    );
    let text = kept(after);
    if !changes || after.show_mode() || before == text {
        return Ok(());
    }
    let undone = step(after.clone(), &Command::Undo)?;
    ensure!(
        kept(&undone) == before,
        "undo right after the change does not take it back{}",
        differ(before, &kept(&undone))
    );
    let redone = step(undone, &Command::Redo)?;
    ensure!(
        kept(&redone) == text,
        "redo right after that undo does not make it again{}",
        differ(&text, &kept(&redone))
    );
    Ok(())
}

/// Checks that the text of the show reads back as the same show, since a
/// show that cinq saves and cannot open again loses the work
pub(super) fn saves(workspace: &Workspace) -> Result<(), String> {
    let text = shown(workspace);
    let read = Workspace::from_show(&text, "/show")
        .map_err(|error| format!("a show that is written cannot be read: {error}"))?;
    ensure!(
        shown(&read) == text,
        "a show that is read back is written differently{}",
        differ(&text, &shown(&read))
    );
    Ok(())
}
