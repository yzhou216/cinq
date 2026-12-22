// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Changes to the configuration file that cinq makes itself, which touch
//! only the line of their setting, so that the rest of the text stays as
//! the operator wrote it, comments and all

#[cfg(test)]
mod tests;

use std::{fs, io, ops::Range, path::Path};

use toml::{Value, de::DeTable};

use super::{MADE, make, write};
use crate::back::Device;

const AUDIO_DEVICE: &str = "audio_device";

/// Keeps the ID of `device` in `file`, making the file when it is not there
/// yet, or takes the setting out for the default device.  The caller holds
/// the lock of its [`Rewriter`](super::Rewriter).
pub(super) fn keep_audio_device(file: &Path, device: &Device) -> Result<(), String> {
    let cannot = |why: String| format!("config.toml cannot keep the audio device: {why}");
    make(file).map_err(|error| cannot(error.to_string()))?;
    // A link to a file that is not there yet leaves make nothing to create,
    // and the write makes the file that the link names
    let text = fs::read_to_string(file)
        .or_else(|error| match error.kind() {
            io::ErrorKind::NotFound => Ok(MADE.to_owned()),
            _ => Err(error),
        })
        .map_err(|error| cannot(error.to_string()))?;
    let changed = with_audio_device(&text, device).map_err(cannot)?;
    if changed == text {
        return Ok(());
    }
    write(file, &changed).map_err(|error| cannot(error.to_string()))
}

/// Returns `text` with `audio_device` set to the ID of `device`, or without
/// it for the default device.  A new setting goes before the first line that
/// is neither blank nor a comment, where it cannot fall into a table.
fn with_audio_device(text: &str, device: &Device) -> Result<String, String> {
    let table = DeTable::parse(text)
        .map_err(|_| "it is not TOML".to_owned())?
        .into_inner();
    let found = table
        .iter()
        .find(|(key, _)| key.get_ref() == AUDIO_DEVICE)
        .map(|(key, value)| (key.span(), value.span()));
    // A table of that name, as `[audio_device]` or `audio_device.a = 1` makes
    // one, has no line of its own to replace or to take out
    if found.as_ref().is_some_and(|(key, value)| {
        text.get(key.end..value.start)
            .is_none_or(|gap| gap.trim() != "=")
    }) {
        return Err("audio_device is a table, not an ID".to_owned());
    }
    let quoted = device
        .id()
        .map(|id| Value::String(id.to_owned()).to_string());
    Ok(match (found, quoted) {
        (Some((_, value)), Some(quoted)) => spliced(text, value, &quoted),
        (Some((key, value)), None) => spliced(text, lines(text, key.start..value.end), ""),
        (None, Some(quoted)) => {
            let ending = line_ending(text);
            let line = format!("{AUDIO_DEVICE} = {quoted}{ending}");
            match first_setting(text) {
                Some(start) => spliced(text, start..start, &line),
                None if text.is_empty() || text.ends_with('\n') => format!("{text}{line}"),
                None => format!("{text}{ending}{line}"),
            }
        }
        (None, None) => text.to_owned(),
    })
}

/// Returns the line ending that the first line of `text` has, so that a line
/// added to a file of CRLF does not leave it mixed
fn line_ending(text: &str) -> &'static str {
    match text.find('\n') {
        Some(newline) if text[..newline].ends_with('\r') => "\r\n",
        _ => "\n",
    }
}

fn spliced(text: &str, range: Range<usize>, with: &str) -> String {
    [&text[..range.start], with, &text[range.end..]].concat()
}

/// Returns the whole lines that `range` lies on, with the line break that
/// ends the last of them
fn lines(text: &str, range: Range<usize>) -> Range<usize> {
    let start = text[..range.start].rfind('\n').map_or(0, |line| line + 1);
    let end = text[range.end..]
        .find('\n')
        .map_or(text.len(), |line| range.end + line + 1);
    start..end
}

/// Returns where the first line that is neither blank nor a comment starts,
/// counted after the byte order mark that some editors write at the start of
/// a file, since a setting before the mark would leave the file unreadable
fn first_setting(text: &str) -> Option<usize> {
    let mark = if text.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    };
    text[mark..]
        .split_inclusive('\n')
        .scan(mark, |start, line| {
            let at = *start;
            *start += line.len();
            Some((at, line.trim_start()))
        })
        .find(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(at, _)| at)
}
