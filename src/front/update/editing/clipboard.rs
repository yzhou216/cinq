// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Copying, cutting, and pasting cues
//!
//! The clipboard is cinq's own, apart from the system clipboard, and lives
//! in the interface state, so that it is neither part of the show nor of
//! what undo takes back.  It outlasts the show that it was filled from:
//! copies hold their files by absolute path, which pasting turns into the
//! path from the directory of the show that takes them, and the cues that
//! they target are kept only in the show they came from, whose identities
//! those are.  Their sends go by the names of the outputs that they had
//! there, since the identity of an output is its place in a show file, and
//! the light cues by those of the instruments, which count from one in each
//! show.

mod copying;
mod instruments;
mod pasting;

use std::collections::BTreeMap;

use crate::back::{Cue, InstrumentId, Output, OutputId};

/// Most cues that one paste or one add adds, even of a clipboard that holds
/// more, which keeps a count typed by mistake from filling the memory
pub(super) const PASTE_LIMIT: usize = 1000;

/// What the status bar tells when a paste finds nothing to paste, as Vim
/// does with its E353
pub(in crate::front::update) const EMPTY: &str = "The clipboard is empty";

/// What the latest copy or cut told, which the status bar shows until the
/// operator does anything else
#[derive(Debug, Clone, PartialEq)]
pub struct Clipped {
    pub told: String,
    /// Whether the notice tells a change that undo takes back, a cut or a
    /// paste, so that the status bar hints the key of undo
    pub cut: bool,
    /// Whether the notice tells that a cue now sends to no output, which
    /// the operator cannot hear
    pub silent: bool,
}

#[derive(Default)]
pub struct Clipboard {
    /// Serial number of the opening that brought the show the cues came
    /// from
    pub(in crate::front::update) show: u64,
    pub(in crate::front::update) cues: Vec<Cue>,
    /// Names of the outputs of that show when the cues were copied, by
    /// identity, which the sends of the cues name
    pub(in crate::front::update) output_names: BTreeMap<OutputId, String>,
    /// Names of the instruments of that show when the cues were copied, by
    /// identity, which the light cues name, for those that no other bears
    pub(in crate::front::update) instrument_names: BTreeMap<InstrumentId, String>,
    /// Outputs copied or cut, in a register of their own, so that copying
    /// an output keeps the cues that were copied
    pub(in crate::front::update) outputs: Register,
}

/// Outputs that were copied or cut last
#[derive(Default)]
pub struct Register {
    /// Serial number of the opening that brought the show they came from
    pub(in crate::front::update) show: u64,
    /// Whether they left the show, so that pasting them back restores them
    pub(in crate::front::update) cut: bool,
    pub(in crate::front::update) outputs: Vec<Output>,
}
