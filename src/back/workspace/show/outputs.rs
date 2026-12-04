// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Outputs as a show file holds them, and the sends of cues by the names
//! of the outputs
//!
//! A file without outputs has Main alone, and a show with Main alone, as it
//! was made, writes none, so that a file written before outputs reads as
//! it did.  Outputs take their identities from their order in the file.

use std::collections::BTreeMap;

use itertools::Itertools;
use serde::{Deserialize, Serialize};

use crate::back::{
    Channels, Device, LEVELS, LOUDEST, Output, OutputId, SILENCE, Sends, output::same_name,
};

/// Output as the file names it.  An output without a device plays on the
/// default device, and its channels count from one, as people count them.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OutputFile {
    name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    device: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    device_name: String,
    channels: String,
    new_cues: Option<f32>,
}

/// Returns the outputs that `files` hold, or why they cannot be read: one
/// without a name, two outputs of one name, channels that are neither one
/// nor two, or a level that no cue could send at
pub(super) fn read(files: Vec<OutputFile>) -> Result<Vec<Output>, String> {
    if files.is_empty() {
        return Ok(vec![Output::main(OutputId(1))]);
    }
    if files.iter().any(|file| file.name.trim().is_empty()) {
        return Err("an output has no name".to_owned());
    }
    if let Some([name, _]) = files
        .iter()
        .map(|file| file.name.as_str())
        .array_combinations()
        .find(|&[a, b]| same_name(a, b))
    {
        return Err(format!("more than one output has the name {}", name.trim()));
    }
    files
        .into_iter()
        .zip(1..)
        .map(|(file, id)| file.output(OutputId(id)))
        .collect()
}

/// Returns the outputs as the file holds them, none for Main alone
pub(super) fn written(outputs: &[Output]) -> Vec<OutputFile> {
    if outputs == [Output::main(OutputId(1))] {
        return Vec::new();
    }
    outputs.iter().map(OutputFile::of).collect()
}

/// Returns `sends`, which the file gives by the names of the outputs, by the
/// identities of `outputs`, or why a name or a level of the cue with the
/// identity `cue` is wrong, such as two names that count as one output,
/// of which one level would drop without a word
pub(super) fn sends_by_id(
    sends: BTreeMap<String, f32>,
    outputs: &[Output],
    cue: u32,
) -> Result<Sends, String> {
    let named = sends
        .into_iter()
        .map(|(name, level)| {
            let output = Output::named(outputs, &name).ok_or_else(|| {
                format!("the cue with the id {cue} sends to {name}, which no output is named")
            })?;
            playable(level, || {
                format!("the cue with the id {cue} sends to {name}")
            })?;
            Ok((output, level))
        })
        .collect::<Result<Vec<_>, String>>()?;
    if let Some((output, _)) = named.iter().duplicates_by(|(output, _)| output.id).next() {
        return Err(format!(
            "the cue with the id {cue} sends to the output {} more than once",
            output.name.trim()
        ));
    }
    Ok(named
        .into_iter()
        .map(|(output, level)| (output.id, level))
        .collect())
}

/// Returns `sends`, or for a cue marked as having lost its outputs while it
/// names none, a send to an output that no show has, so that the cue plays
/// on none as it did, and a name that an output gets later does not take it
/// back.  Identities from the file start at 1.
pub(super) fn stranded(sends: Sends, no_output: bool) -> Sends {
    if no_output && sends.is_empty() {
        Sends::from([(OutputId(0), 0.0)])
    } else {
        sends
    }
}

/// Returns `sends` by the names of the outputs, leaving out those to
/// outputs that have gone
pub(super) fn sends_by_name(sends: &Sends, outputs: &[Output]) -> BTreeMap<String, f32> {
    outputs
        .iter()
        .filter_map(|output| Some((output.name.clone(), *sends.get(&output.id)?)))
        .collect()
}

/// Returns an error that says what, then why no cue could play at `level`,
/// since one typed wrong by hand, such as 60 for -60, would play at a
/// thousand times the amplitude of its file
fn playable(level: f32, what: impl Fn() -> String) -> Result<(), String> {
    if LEVELS.contains(&level) {
        Ok(())
    } else {
        Err(format!(
            "{} at {level} dB, which is not between {SILENCE} and {LOUDEST} dB",
            what()
        ))
    }
}

impl OutputFile {
    fn output(self, id: OutputId) -> Result<Output, String> {
        let channels = Channels::parse(&self.channels).ok_or_else(|| {
            format!(
                "the output {} plays on the channels {}, which are neither one channel nor two, \
                 counted from 1",
                self.name, self.channels
            )
        })?;
        if let Some(level) = self.new_cues {
            playable(level, || {
                format!("new cues send to the output {}", self.name)
            })?;
        }
        let device = if self.device.is_empty() {
            Device::Default
        } else {
            Device::Named {
                id: self.device,
                name: self.device_name,
            }
        };
        Ok(Output {
            id,
            name: self.name,
            device,
            channels,
            new_cues: self.new_cues,
        })
    }

    fn of(output: &Output) -> Self {
        let (device, device_name) = match &output.device {
            Device::Default => (String::new(), String::new()),
            Device::Named { id, name } => (id.clone(), name.clone()),
        };
        Self {
            name: output.name.clone(),
            device,
            device_name,
            channels: output.channels.to_string(),
            new_cues: output.new_cues,
        }
    }
}
