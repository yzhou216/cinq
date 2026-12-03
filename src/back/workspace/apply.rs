// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Applying of a command to the workspace, which hands each to the rule that
//! carries it out

use super::{Command, Workspace, history::Kept};

impl Workspace {
    /// Returns the workspace with a command applied.  Commands that change
    /// cues do nothing in show mode, which only allows playback and moves
    /// of standby, and undo and redo there take back and make again only
    /// moves of standby.
    pub fn apply(self, command: Command) -> Self {
        match command {
            command if self.show_mode && command.edits() => self,
            Command::Go { list } => self.go(list),
            Command::Panic => self.panic(),
            Command::Pause(paused) => self.paused(paused),
            Command::Stop(id) => self.stopped(id),
            Command::Start(id) => self.started_cue(id, 0.0).tick(0.0),
            Command::Hold(id) => self.held(id),
            Command::Resume(id) => self.resumed(id),
            Command::GoTo(id) => self.moved_to(id),
            Command::Tick(seconds) => self.tick(seconds),
            Command::Standby { list, cue } => self.moved_standby(list, cue),
            Command::ShowMode(show_mode) => Self { show_mode, ..self },
            Command::Heard { cue, run, played } => self.heard(cue, run, played),
            Command::Loaded {
                cue,
                file,
                media,
                seen,
            } => self.loaded(cue, &file, media, seen),
            Command::EndRun => self.run_ended(),
            Command::Undo => self.undone(),
            Command::Redo => self.redone(),
            Command::Add {
                list,
                kind,
                at,
                count,
            } => self.added(list, kind, at, count),
            Command::Paste {
                list,
                cues,
                at,
                identity,
            } => self.pasted(list, cues, at, identity),
            Command::Delete(ids) => self.deleted(&ids, false),
            Command::Cut(ids) => self.deleted(&ids, true),
            Command::Move { cue, by } => self.moved(cue, by),
            Command::Indent(ids) => self.indented(&ids),
            Command::Outdent(ids) => self.outdented(&ids),
            Command::Collapse { cues, collapsed } => self.collapsed(&cues, collapsed),
            Command::Edit(id, edit) => self.edited(id, edit),
            Command::Patch(edit) => self.patched(edit),
            Command::Restore(lists, outputs, patch) => self.restored(Kept {
                lists,
                outputs,
                patch,
            }),
            Command::AddOutput { at, count, anchor } => self.added_output(at, count, anchor),
            Command::DeleteOutputs(ids) => self.deleted_outputs(&ids, false),
            Command::CutOutputs(ids) => self.deleted_outputs(&ids, true),
            Command::PasteOutputs {
                at,
                outputs,
                identity,
                anchor,
            } => self.pasted_outputs(at, outputs, identity, anchor),
            Command::MoveOutput { output, by } => self.moved_output(output, by),
            Command::EditOutput(id, edit) => self.edited_output(id, edit),
        }
    }
}
