// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Hints that fit the room of the bar, and what the latest change told,
//! which shortens at a word once no key can give way
//!
//! Cutting the status where the room ends would leave half a word of the
//! name of the show, so a notice that does not fit gives way itself, at a
//! word, and ends in an ellipsis, as it does at the edge of a room too short
//! for even its first word.

use std::iter;

use itertools::Itertools;
use unicode_width::UnicodeWidthStr;

use super::{LINE, giving_way};
use crate::front::{
    keymap::Action,
    notice::Notice,
    view::widget::{ELLIPSIS, shortened as cut_short},
};

/// Fewest words of a notice that stay once it is cut at its end, since
/// `Added cue…` has lost the number that told which cue
const LEAST_WORDS: usize = 3;

/// Fewest words that stay before the ellipsis of a cut that keeps the cue
/// that the notice names and what follows it, as in `Undid… cue 6.5`
const LEAST_BEFORE: usize = 1;

/// Returns the hints joined, each one whole, without as many of those
/// that give way as it takes for the rest to fit in `room` columns
pub(super) fn fitted(
    hints: &[(Option<Action>, String)],
    room: usize,
    yielding: &[Action],
) -> String {
    giving_way(
        yielding,
        |gone| {
            hints
                .iter()
                .filter(|(action, _)| !action.is_some_and(|action| gone.contains(&action)))
                .map(|(_, hint)| hint)
                .join(LINE)
        },
        |hints| hints.width() <= room,
    )
}

/// Returns the hints that `hints` gives for what the latest change `told`,
/// as [`fitted`] joins them in `room` columns.  Where they still do not fit
/// once every key has given way, the notice is cut as [`shortened`] orders,
/// after the longest of its words that lets them fit.  The keys of
/// `outlasting` give way only after the notice has been cut to its shortest,
/// so that the key that leaves a field stays where a long notice would take
/// its room.  A notice that cannot be cut to [`LEAST_WORDS`] words is left
/// out for the keys that fit.  Where not even that fits, the hints are cut at
/// the edge of the room with an ellipsis, so that no text runs past it.  A
/// notice that is `silent` keeps its words whole once its keys have gone.
pub(super) fn shown(
    hints: impl Fn(Option<String>) -> Vec<(Option<Action>, String)>,
    told: Option<Notice>,
    silent: bool,
    room: usize,
    yielding: &[Action],
    outlasting: &[Action],
) -> String {
    let fits = |joined: &String| joined.width() <= room;
    let giving = yielding
        .iter()
        .copied()
        .filter(|action| !outlasting.contains(action))
        .collect::<Vec<_>>();
    let cut = |yielding: &[Action]| {
        let shorter = told
            .iter()
            .flat_map(|told| shortened(told, silent))
            .map(Some);
        iter::once(told.as_ref().map(Notice::joined))
            .chain(shorter)
            .map(|told| fitted(&hints(told), room, yielding))
            .find(fits)
    };
    // Notice cut to a stub says nothing, so the keys keep the room instead
    let dropped = |yielding: &[Action]| {
        Some(fitted(&hints(None), room, yielding))
            .filter(|joined| !joined.is_empty() && fits(joined))
    };
    [giving.as_slice(), yielding]
        .into_iter()
        .find_map(|yielding| cut(yielding).or_else(|| dropped(yielding)))
        .unwrap_or_else(|| match room {
            // Ellipsis alone would take a column that is not there
            0 => String::new(),
            _ => cut_short(
                &fitted(&hints(told.as_ref().map(Notice::joined)), room, yielding),
                room,
            ),
        })
}

/// Returns `told` with the keys after its words that only teach given up,
/// all but the last, which takes the change back, then with that key given up
/// too where the notice is of a cue gone silent, then with the words before
/// the cue that its words name given up for an ellipsis, a word fewer
/// each time, then cut after each word of the part in turn, the longest
/// first, with an ellipsis in place of the rest of the part, which a comma
/// needs not, since the clause before it is whole
fn shortened(told: &Notice, silent: bool) -> impl Iterator<Item = String> + '_ {
    let head = told.words.to_string();
    // Of several keys, only the last, which takes the change back, stays
    let last = told.keys.last().filter(|_| told.keys.len() > 1);
    let rest = last.map_or_else(|| told.keys_after(), |last| format!("{LINE}{last}"));
    let lighter = last.map(|_| format!("{head}{rest}"));
    // A cue gone silent is what the operator cannot hear, so that its words
    // outlast the key that takes the change back, which the keys teach
    let bare = silent.then(|| head.clone());
    let words = |text: &str| text.split_whitespace().count();
    let spaces_of = |text: &str| text.match_indices(' ').map(|(end, _)| end).collect_vec();
    // The cue that the notice names and what follows it tell which cue the
    // change was to, so that the cuts that drop the words before them come
    // before any that drops them
    let lead = told.words.lead();
    let middles = told
        .words
        .named()
        .map(|named| {
            spaces_of(lead)
                .into_iter()
                .rev()
                .filter(|&end| words(&lead[..end]) >= LEAST_BEFORE)
                .map(|end| {
                    let kept = lead[..end].trim_end_matches([',', ':', ';']);
                    format!("{kept}{ELLIPSIS}{named}{rest}")
                })
                .collect_vec()
        })
        .unwrap_or_default();
    let cuts = spaces_of(&head)
        .into_iter()
        .rev()
        .filter(|&end| words(&head[..end]) >= LEAST_WORDS)
        .map(|end| {
            let clause = head[..end].ends_with(',');
            let kept = head[..end].trim_end_matches([',', ':', ';']);
            let stop = if clause || kept.ends_with(ELLIPSIS) {
                ""
            } else {
                ELLIPSIS
            };
            format!("{kept}{stop}{rest}")
        })
        .collect_vec();
    lighter.into_iter().chain(bare).chain(middles).chain(cuts)
}
