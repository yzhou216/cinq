// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Instruments that light cues pasted into another show set

use std::collections::BTreeMap;

use crate::back::{Instrument, InstrumentId};

/// Returns the instruments of `patch` that bear a name no other instrument
/// bears, by that name as the operator reads it, since the identity of an
/// instrument counts from one in each show and says nothing across shows
pub(super) fn by_name(patch: &[Instrument]) -> BTreeMap<String, InstrumentId> {
    let named = patch.iter().fold(
        BTreeMap::<String, Vec<InstrumentId>>::new(),
        |mut named, instrument| {
            named
                .entry(instrument.to_string())
                .or_default()
                .push(instrument.id);
            named
        },
    );
    named
        .into_iter()
        .filter_map(|(name, ids)| match ids[..] {
            [id] => Some((name, id)),
            _ => None,
        })
        .collect()
}

/// Returns the names by which `patch` tells its instruments apart, by identity
pub(super) fn names_of(patch: &[Instrument]) -> BTreeMap<InstrumentId, String> {
    by_name(patch)
        .into_iter()
        .map(|(name, id)| (id, name))
        .collect()
}
