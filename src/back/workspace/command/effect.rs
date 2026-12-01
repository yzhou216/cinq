// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a command does to the show, and the rules that classify each command

use super::Command;

/// What a command does to the show, which decides whether show mode allows
/// it and whether the text of the show file needs bringing up to date
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Plays, stops, or records something, and leaves the file as it was
    Playback,
    /// Edits the show, which show mode forbids
    Edit,
    /// Changes the text of the file without being an edit, which show mode
    /// allows: undo, redo, and collapsing a group
    Text,
}

impl Command {
    /// Returns what the command does to the show.  No arm is a wildcard, so
    /// that a new command fails to compile until it is classified.
    pub fn effect(&self) -> Effect {
        match self {
            Command::Add { .. }
            | Command::Paste { .. }
            | Command::Delete(_)
            | Command::Cut(_)
            | Command::Move { .. }
            | Command::Indent(_)
            | Command::Outdent(_)
            | Command::Edit(..)
            | Command::Patch(_)
            | Command::Restore(..)
            | Command::AddOutput { .. }
            | Command::DeleteOutputs(_)
            | Command::CutOutputs(_)
            | Command::PasteOutputs { .. }
            | Command::MoveOutput { .. }
            | Command::EditOutput(..) => Effect::Edit,
            Command::Undo | Command::Redo | Command::Collapse { .. } => Effect::Text,
            Command::Go { .. }
            | Command::Panic
            | Command::Pause(_)
            | Command::Stop(_)
            | Command::Start(_)
            | Command::Hold(_)
            | Command::Resume(_)
            | Command::GoTo(_)
            | Command::Tick(_)
            | Command::Standby { .. }
            | Command::ShowMode(_)
            | Command::EndRun
            | Command::Heard { .. }
            | Command::Loaded { .. } => Effect::Playback,
        }
    }

    /// Returns whether the command edits the show, which show mode forbids
    pub fn edits(&self) -> bool {
        self.effect() == Effect::Edit
    }

    /// Returns whether the command can change the text of the show file
    pub fn changes_text(&self) -> bool {
        self.effect() != Effect::Playback
    }
}
