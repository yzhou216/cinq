// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace, which holds the cue lists and the cues playing from them
//!
//! Playback here is bookkeeping without side effects: fired cues count
//! time, fades move levels, stop cues end other cues, start and pause cues
//! fire and hold them, and GoTo cues move standby.  The audio output in
//! [`super::Audio`] turns the result into sound, the video output in
//! [`super::Video`] into pictures, the light output in [`super::Lights`]
//! into DMX, and the network output in [`super::Network`] into messages.
//! A [`Command`] asks for each change, and an [`Active`] records each cue
//! that GO has fired.

mod apply;
mod checks;
mod command;
mod editing;
mod files;
mod history;
mod lookup;
mod outputs;
mod replacing;
mod revision;
mod running;
mod show;
#[cfg(test)]
pub(super) mod tests;

use std::{collections::BTreeMap, iter, path::PathBuf};

pub use command::{Command, Found, Identity, Place};
pub use editing::{Losses, Names};
pub use history::{Change, Turn};
pub use revision::Revision;
pub use running::active::{Active, Phase};
pub use show::Draft;

use crate::back::{CueList, Instrument, InstrumentId, Outgoing, Output, OutputId};
pub use checks::Unlit;
use history::History;
use running::lighting::Dimmer;
pub use running::lighting::{Universe, dmx};

/// Show as a whole
///
/// A show always holds at least one cue list, which the front end shows,
/// and at least one output.
#[derive(Debug, Clone)]
pub struct Workspace {
    lists: Vec<CueList>,
    outputs: Vec<Output>,
    next_output: u32,
    patch: Vec<Instrument>,
    /// Level of each instrument that a light cue has set
    dimmers: BTreeMap<InstrumentId, Dimmer>,
    active: Vec<Active>,
    /// Messages of network cues started since the network output last took
    /// them
    outbox: Vec<Outgoing>,
    /// Lock on editing during a performance, which leaves playback alone
    show_mode: bool,
    /// Identity the next added cue receives, counted past the largest
    /// identity, so that a show whose identities run out adds no cue
    /// rather than one that shares an identity
    next_id: u64,
    next_run: u32,
    directory: PathBuf,
    history: History,
    /// Count of the changes to what cues hold of their files, which each
    /// file read raises, as does each cue given another file to read
    reads: u64,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

/// Returns the identity past every identity of a cue and every target of a
/// cue, since a target whose cue is gone is kept and a show file saves it
/// as it is, so that a new cue must not take it
fn next_id(lists: &[CueList]) -> u64 {
    lists
        .iter()
        .flat_map(|list| &list.cues)
        .flat_map(|cue| iter::once(cue.id).chain(cue.target))
        .map(|id| u64::from(id.0) + 1)
        .max()
        .unwrap_or(1)
}

fn listed(lists: Vec<CueList>) -> Vec<CueList> {
    if lists.is_empty() {
        vec![CueList::new("Main", Vec::new())]
    } else {
        lists
    }
}

impl Workspace {
    pub fn new(lists: Vec<CueList>) -> Self {
        let lists = listed(lists);
        Self {
            next_id: next_id(&lists),
            lists,
            outputs: vec![Output::main(OutputId(1))],
            next_output: 2,
            patch: Vec::new(),
            dimmers: BTreeMap::new(),
            active: Vec::new(),
            outbox: Vec::new(),
            show_mode: false,
            next_run: 0,
            directory: PathBuf::new(),
            history: History::default(),
            reads: 0,
        }
    }
}
