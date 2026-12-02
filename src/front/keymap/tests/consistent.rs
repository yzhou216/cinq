// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns every key of a binding of `keymap`, with a few digits, which are
/// the keys that a test types
fn alphabet(keymap: &Keymap) -> Vec<Press> {
    keymap
        .bound()
        .flat_map(|(_, keys)| keys.iter().copied())
        .chain(keys("0 2 3"))
        .unique()
        .collect()
}

/// Returns the keys typed halfway that a few more keys reach, no key alone
/// among them
fn halfway(keymap: &Keymap, alphabet: &[Press]) -> Vec<Vec<Press>> {
    (0..3)
        .fold(vec![Vec::new()], |seen, _| {
            let more: Vec<_> = seen
                .iter()
                .flat_map(|pending| {
                    alphabet
                        .iter()
                        .map(|&press| keymap.parse(pending, press).pending)
                })
                .collect();
            seen.into_iter().chain(more).unique().collect()
        })
        .into_iter()
        .filter(|pending| !pending.iter().all(|press| press.digit().is_some()))
        .collect()
}

fn written_sorted(presses: impl Iterator<Item = Press>) -> Vec<String> {
    presses
        .map(|press| written(&[press]))
        .unique()
        .sorted()
        .collect()
}

fn keymaps() -> Vec<Keymap> {
    vec![
        Keymap::default(),
        Keymap::default().with(Action::Next, vec![keys("j"), keys("d j")]),
        Keymap::default().with(Action::Cut, vec![keys("D D")]),
    ]
}

#[test]
fn the_box_lists_the_keys_that_the_parser_does_not_drop() {
    keymaps().iter().for_each(|keymap| {
        let alphabet = alphabet(keymap);
        halfway(keymap, &alphabet).iter().for_each(|pending| {
            let kept = alphabet.iter().copied().filter(|&press| {
                press.digit().is_none()
                    && !keymap.acts_at_once(press)
                    && keymap.parse(pending, press) != Outcome::default()
            });
            let listed = keymap
                .continuations(pending)
                .filter_map(|(rest, ..)| rest.first().copied())
                .filter(|press| !keymap.acts_at_once(*press));
            assert_eq!(
                written_sorted(listed),
                written_sorted(kept),
                "after {}",
                written(pending)
            );
        });
    });
}

#[test]
fn the_count_that_the_status_bar_shows_is_the_count_that_the_motion_gets() {
    keymaps().iter().for_each(|keymap| {
        let alphabet = alphabet(keymap);
        halfway(keymap, &alphabet).iter().for_each(|pending| {
            let motion = typed_on_pending(keymap, pending, "j");
            if let Some((_, _, count)) = motion.across() {
                assert_eq!(
                    count,
                    keymap.pending_count(pending),
                    "after {}",
                    written(pending)
                );
            }
        });
    });
}

fn typed_on_pending(keymap: &Keymap, pending: &[Press], text: &str) -> Outcome {
    keys(text).into_iter().fold(
        Outcome {
            pending: pending.to_vec(),
            ..Outcome::default()
        },
        |outcome, press| keymap.parse(&outcome.pending, press),
    )
}
