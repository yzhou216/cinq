// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;

use super::{
    super::*,
    checks::{self, differ, ensure, kept, step},
    commands,
    dice::Dice,
    show,
};

/// Returns the commands that a seed makes, each chosen for the show that the
/// ones before it left
pub(super) fn commands(seed: u64, steps: usize) -> Vec<Command> {
    let dice = &mut Dice::new(seed);
    let mut clipboard = Vec::new();
    let mut workspace = show::start();
    (0..steps)
        .map(|_| {
            let command = commands::command(&workspace, dice, &mut clipboard);
            workspace = workspace.clone().apply(command.clone());
            command
        })
        .collect()
}

/// Applies `commands` to the starting show, checking the show after each,
/// then takes back every change and makes every change again, which must
/// bring the show back to how it began and how it ended
pub(super) fn verdict(commands: &[Command]) -> Result<(), String> {
    let start = show::start();
    let first = kept(&start);
    let mut seen = HashSet::from([first.clone()]);
    let end = commands
        .iter()
        .enumerate()
        .try_fold(start, |before, (index, command)| {
            let text = kept(&before);
            let locked = before.show_mode().then(|| text.clone());
            let after = step(before, command)
                .map_err(|error| format!("{error}, step {index} {command:?}"))?;
            ensure!(
                locked.is_none_or(|text| text == kept(&after)),
                "a command changes the show in show mode, step {index} {command:?}"
            );
            checks::show(&after).map_err(|error| format!("{error}, step {index} {command:?}"))?;
            checks::reverts(&text, &after, command)
                .map_err(|error| format!("{error}, step {index} {command:?}"))?;
            if index % 10 == 0 {
                checks::saves(&after)
                    .map_err(|error| format!("{error}, step {index} {command:?}"))?;
            }
            seen.insert(kept(&after));
            Ok::<_, String>(after)
        })?;

    let back = |from: Workspace, command: Command, name: &str| {
        let text = kept(&from);
        (0..=commands.len())
            .try_fold((from, text), |(workspace, before), index| {
                let after = step(workspace, &command)?;
                checks::show(&after)?;
                let text = kept(&after);
                ensure!(
                    seen.contains(&text),
                    "{name} {index} reaches a show that it never had{}",
                    differ(&before, &text)
                );
                Ok::<_, String>((after, text))
            })
            .map(|(workspace, _)| workspace)
    };
    let end = step(end, &Command::ShowMode(false))?;
    checks::saves(&end)?;
    let top = back(end, Command::Redo, "redo of the rest")?;
    let last = kept(&top);
    let undone = back(top, Command::Undo, "undo")?;
    ensure!(
        kept(&undone) == first,
        "undo of all leaves the show changed{}",
        differ(&first, &kept(&undone))
    );
    let redone = back(undone, Command::Redo, "redo")?;
    ensure!(
        kept(&redone) == last,
        "redo of all leaves the show changed{}",
        differ(&last, &kept(&redone))
    );
    Ok(())
}

/// Returns `commands` with as many removed as keep it failing, by trying
/// to leave out ever smaller runs of them
pub(super) fn shrunk(commands: Vec<Command>) -> Vec<Command> {
    let wanted = verdict(&commands).err().unwrap_or_default();
    let mut size = commands.len();
    let mut kept = commands;
    while size > 0 {
        let mut at = 0;
        while at < kept.len() {
            let trial: Vec<Command> = kept
                .iter()
                .enumerate()
                .filter(|(index, _)| !(at..at + size).contains(index))
                .map(|(_, command)| command.clone())
                .collect();
            if verdict(&trial).is_err_and(|error| kind(&error) == kind(&wanted)) {
                kept = trial;
            } else {
                at += size;
            }
        }
        size /= 2;
    }
    kept
}

/// Returns what a failure says before its first number, to tell failures of
/// one kind from another while shrinking
fn kind(error: &str) -> &str {
    error
        .split(|c: char| c.is_ascii_digit())
        .next()
        .unwrap_or("")
}
