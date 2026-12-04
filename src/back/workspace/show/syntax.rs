// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a TOML error lies in the text of a show file

use itertools::Itertools;

/// Returns what keeps `text` from being TOML or a show in one line, led by
/// where it lies, since the drawing of the line and the caret that the error
/// holds would not fit where the problem is told
pub(super) fn read_problem(text: &str, error: &toml::de::Error) -> String {
    let message = error.message().lines().join(" ");
    let message = without_known_fields(&message);
    match error.span() {
        Some(span) => {
            let before = text.get(..span.start).unwrap_or(text);
            let line = before.matches('\n').count() + 1;
            let column = before
                .rsplit('\n')
                .next()
                .map_or(0, |row| row.chars().count())
                + 1;
            let place = table_place(text, span.start)
                .map(|place| format!("{place}: "))
                .unwrap_or_default();
            format!("line {line}, column {column}: {place}{message}")
        }
        None => message.to_owned(),
    }
}

/// Returns `message` without the list of every known field that serde adds
/// to an unknown one, which for a cue is long enough to push the unknown
/// key out of the width of the status bar.  The list follows the key, so
/// the last separator ends it even if the key holds the words of one.
fn without_known_fields(message: &str) -> &str {
    message
        .strip_prefix("unknown field ")
        .and_then(|_| message.rsplit_once(", expected "))
        .map_or(message, |(unknown, _)| unknown)
}

/// Returns which output the error at byte `start` of `text` lies in, as
/// `output 2`, where it lies at the head of an `[[output]]` table, as a
/// field that the table lacks does, so that a show with twenty outputs
/// names the one.  The spans that the parser gives each table of the array
/// tell the head from the lines of the text, whatever a comment after it
/// says.
fn table_place(text: &str, start: usize) -> Option<String> {
    let document = toml::de::DeTable::parse(text).ok()?;
    let (_, outputs) = document
        .get_ref()
        .iter()
        .find(|(key, _)| key.get_ref().as_ref() == "output")?;
    outputs
        .get_ref()
        .as_array()?
        .iter()
        .position(|table| table.span().start == start)
        .map(|index| format!("output {}", index + 1))
}
