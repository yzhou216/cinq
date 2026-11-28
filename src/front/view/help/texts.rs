// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sentences of the help page that name the keys of the keymap in use

use itertools::Itertools;

use crate::front::keymap::{Action, Keymap};

/// Sentences of the first steps, where each placeholder of `KEYS` stands for
/// the key of its action
const STEPS: [&str; 10] = [
    "{go} is GO, which fires the standby cue.",
    "{panic} is Panic, which stops everything.",
    "{next} and {previous} move the selection.",
    "{standby} puts the selected cue on standby.",
    "{add} adds a cue below, and {name} names it.",
    "{undo} undoes a change.",
    "{next_field} moves through the fields to the File field, where Enter chooses a file.",
    "{hint} labels each place to click.",
    "{close} closes this page, and {standby} opens the tutorial.",
    "{save} saves the show.",
];

const KEYS: [(&str, Action); 12] = [
    ("{go}", Action::Go),
    ("{panic}", Action::Panic),
    ("{next}", Action::Next),
    ("{previous}", Action::Previous),
    ("{standby}", Action::Standby),
    ("{add}", Action::AddBelow),
    ("{name}", Action::ChangeName),
    ("{undo}", Action::Undo),
    ("{next_field}", Action::NextField),
    ("{hint}", Action::Hint),
    ("{close}", Action::CloseHelp),
    ("{save}", Action::Save),
];

/// Tells in a few lines what to press first, with the keys of the keymap in
/// use, since the table below puts the keys of scrolling before those that
/// add and name a cue.  A sentence that needs a key the keymap leaves unbound
/// is left out, as the table leaves out its action.
pub(super) fn first_steps(keymap: &Keymap) -> String {
    let steps = STEPS
        .into_iter()
        .filter_map(|sentence| {
            KEYS.into_iter()
                .filter(|(mark, _)| sentence.contains(mark))
                .try_fold(sentence.to_owned(), |told, (mark, action)| {
                    keymap.key(action).map(|key| told.replace(mark, &key))
                })
        })
        .chain(["The table lists every key.".to_owned()])
        .join("  ");
    format!("First steps: {steps}")
}

/// Tells what a count typed before a key does, which is the same for the
/// cues and the outputs that show in their place
pub(super) fn counts(keymap: &Keymap) -> String {
    let example = keymap
        .key(Action::Next)
        .map_or_else(String::new, |keys| format!(", as in 3 {keys}"));
    format!(
        "A count typed before a key repeats a move{example}.  It goes that many places back or forward, undoes or redoes that many changes, copies, cuts, deletes, or adds that many cues or outputs, indents or outdents that many cues, pastes that many times, goes that many matches along, scrolls that many rows, and goes that many pages down or up.  It picks the row for the first and last cue and for putting a row in place, the row in view for the top and bottom rows, and the tab for the next tab, and sets the rows of a half page."
    )
}

/// Returns what the operators do, with the `keys` of the keymap that start
/// one, or nothing where the keymap has none
pub(super) fn operators(keymap: &Keymap) -> Option<String> {
    Some(keymap.operator_keys())
        .filter(|keys| !keys.is_empty())
        .map(|keys| format!("After {}, a key that selects the next, previous, first, or last cue or output applies the action to the cues or outputs from the selection to where that key would move it.  A count before the operator, before the key, or both counts the move, and the two multiply.", keys.join(" or ")))
}
