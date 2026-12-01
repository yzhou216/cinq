// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Binding the entries of the `[keys]` table over a keymap

use std::slice;

use itertools::Itertools;
use toml::{
    Spanned,
    de::{DeString, DeTable, DeValue},
};

use super::{Problem, SETTINGS, spanned};
use crate::front::keymap::{Action, Keymap, binding};

/// Binds the entries of `[keys]` over `keymap`, with the problem of a `keys`
/// that is not a table
pub(super) fn bind_keys(keymap: Keymap, table: &DeTable) -> (Keymap, Vec<Problem>) {
    match table.get("keys").map(spanned) {
        Some((DeValue::Table(keys), _)) => bind(keymap, keys, ""),
        Some((_, span)) => (keymap, vec![Problem::at(span, "keys should be a table")]),
        None => (keymap, Vec::new()),
    }
}

pub(super) fn bind<'a>(
    keymap: Keymap,
    entries: impl IntoIterator<Item = (&'a Spanned<DeString<'a>>, &'a Spanned<DeValue<'a>>)>,
    place: &str,
) -> (Keymap, Vec<Problem>) {
    entries.into_iter().fold(
        (keymap, Vec::new()),
        |(keymap, mut problems), (name, value)| {
            let (keymap, more) = entry(keymap, name, value);
            let more = more.into_iter().map(|problem| Problem {
                message: format!("{place}{}", problem.message),
                ..problem
            });
            problems.extend(more);
            (keymap, problems)
        },
    )
}

/// Returns what to say of a setting added below a table, which lands in it,
/// where only the cause helps
pub(super) fn below_a_table(name: &str) -> Option<String> {
    SETTINGS
        .contains(&name)
        .then(|| format!("`{name}` is a setting, which belongs above the first table"))
}

fn entry(
    keymap: Keymap,
    name: &Spanned<DeString>,
    value: &Spanned<DeValue>,
) -> (Keymap, Vec<Problem>) {
    let Ok(action) = name.get_ref().parse::<Action>() else {
        let unknown =
            below_a_table(name.get_ref()).unwrap_or_else(|| format!("no action is named `{name}`"));
        return (keymap, vec![Problem::at(name.span(), unknown)]);
    };
    let values = match value.get_ref() {
        DeValue::Array(values) => &values[..],
        _ => slice::from_ref(value),
    };
    let (sequences, problems): (Vec<_>, Vec<_>) = values
        .iter()
        .map(|value| {
            let keys = match value.get_ref() {
                DeValue::String(text) => {
                    binding(text).map_err(|problem| format!("{name}: {problem}"))
                }
                _ => Err(format!("{name} should be keys or a list of keys")),
            };
            keys.map_err(|problem| Problem::at(value.span(), problem))
        })
        .partition_result();
    let sequences: Vec<_> = sequences.into_iter().unique().collect();
    // Entry of which no key can be read keeps the keys of the action, so that
    // a slip leaves GO and Panic bound, but an empty list unbinds on purpose
    if sequences.is_empty() && !problems.is_empty() && keymap.key(action).is_some() {
        let kept = Problem::at(
            value.span(),
            format!("{name} keeps {}", keymap.listed(action)),
        );
        return (keymap, [problems, vec![kept]].concat());
    }
    (keymap.with(action, sequences), problems)
}
