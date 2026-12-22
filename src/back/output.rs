// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Outputs of a show, the named places that its cues send their sound to
//!
//! An output plays on one channel of an audio device, as a subwoofer
//! does, or on two, left first, as a pair of speakers does.  Cues name
//! outputs and never devices or channels, so that moving an output to other
//! channels, or to another device at another venue, moves every cue that
//! sends to it at once.  A show always has an output, and a show file that
//! names none has Main, on the first two channels of the default device.

mod channels;
#[cfg(test)]
mod tests;

pub use channels::{Channels, DEVICE_CHANNELS};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutputId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Device {
    /// Default device of the machine, which config.toml can choose
    #[default]
    Default,
    /// Device by its ID, and by the name it had when it was chosen, which
    /// finds it on a machine that gives it another ID
    Named { id: String, name: String },
}

impl Device {
    /// Returns the device whose ID is `id`, of a name not known, as
    /// config.toml names the device that outputs on the default device play
    /// on
    pub fn by_id(id: &str) -> Self {
        Self::Named {
            id: id.to_owned(),
            name: String::new(),
        }
    }

    /// Returns the ID of the device, or none for the default device
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Default => None,
            Self::Named { id, .. } => Some(id),
        }
    }

    /// Returns whether `other` is the same device, which its ID alone tells,
    /// since a name from before the device was renamed finds the same one
    pub fn same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Named { id, .. }, Self::Named { id: other, .. }) => id == other,
            (Self::Default, Self::Default) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    pub id: OutputId,
    pub name: String,
    pub device: Device,
    pub channels: Channels,
    /// Level in dB at which new cues send here, or none for new cues to
    /// send elsewhere
    pub new_cues: Option<f32>,
}

/// Returns the output that moved, where `after` holds the outputs of
/// `before` in another order: of the two outputs at the first place where
/// the orders differ, the one whose removal from both orders leaves the
/// others in the same order.  Where both qualify, as when two neighbors swap,
/// `prefer` is the one, if it is one of them, else the one that was there
/// first.
pub fn output_moved_between<'a>(
    before: &[Output],
    after: &'a [Output],
    prefer: Option<OutputId>,
) -> Option<&'a Output> {
    let row = before
        .iter()
        .zip(after)
        .position(|(was, now)| was.id != now.id)?;
    let without = |outputs: &[Output], id: OutputId| -> Vec<OutputId> {
        outputs
            .iter()
            .map(|output| output.id)
            .filter(|other| *other != id)
            .collect()
    };
    let candidates = [before[row].id, after[row].id];
    prefer
        .filter(|id| candidates.contains(id))
        .into_iter()
        .chain(candidates)
        .find(|&id| without(after, id) == without(before, id))
        .and_then(|id| after.iter().find(|output| output.id == id))
}

/// Returns whether two output names are the same, which they are where they
/// differ only by spaces around them, since the list, the sends, and the
/// sidebar show them alike
pub fn same_name(a: &str, b: &str) -> bool {
    a.trim() == b.trim()
}

impl Output {
    /// Returns the output that a show has when its file names none
    pub fn main(id: OutputId) -> Self {
        Self {
            id,
            name: "Main".to_owned(),
            device: Device::Default,
            channels: Channels::MAIN,
            new_cues: Some(0.0),
        }
    }

    /// Returns whether the output goes by `name`, which is the same name with
    /// or without spaces around it
    pub fn is_named(&self, name: &str) -> bool {
        same_name(&self.name, name)
    }

    /// Returns the output of `outputs` that goes by `name`, which is the
    /// one place that matches a name from a show file or a clipboard
    pub fn named<'a>(outputs: &'a [Output], name: &str) -> Option<&'a Output> {
        outputs.iter().find(|output| output.is_named(name))
    }

    pub(super) fn edited(self, edit: OutputEdit) -> Self {
        match edit {
            OutputEdit::Name(name) => Self { name, ..self },
            OutputEdit::Device(device) => Self { device, ..self },
            OutputEdit::Channels(channels) => Self { channels, ..self },
            OutputEdit::NewCues(new_cues) => Self { new_cues, ..self },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum OutputEdit {
    Name(String),
    Device(Device),
    Channels(Channels),
    NewCues(Option<f32>),
}

/// Level in dB at which a cue sends to each output that it plays on
pub type Sends = BTreeMap<OutputId, f32>;
