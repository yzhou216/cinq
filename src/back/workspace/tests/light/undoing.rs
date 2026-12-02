// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::PatchEdit;

fn remove(id: u32) -> Command {
    Command::Patch(PatchEdit::Remove(InstrumentId(id)))
}

fn rename(name: &str) -> Command {
    Command::Patch(PatchEdit::Name(InstrumentId(1), name.to_owned()))
}

fn names(workspace: &Workspace) -> Vec<&str> {
    workspace
        .patch()
        .iter()
        .map(|instrument| instrument.name.as_str())
        .collect()
}

#[test]
fn an_instrument_removed_and_brought_back_in_a_fade_goes_on_fading() {
    let fading = lit(vec![light(1, &[(1, 100.0)])])
        .apply(GO)
        .apply(tick(2.0));
    let removed = fading.apply(remove(1)).apply(tick(1.0));
    assert_eq!(removed.universes()[&1][..2], [0, 0]);
    let back = removed.apply(Command::Undo);
    assert_eq!(back.universes()[&1][..2], [191, 0]);
    assert_eq!(back.apply(tick(1.0)).universes()[&1][..2], [255, 0]);
}

#[test]
fn removing_the_louder_of_two_instruments_on_one_address_lowers_it_and_undo_raises_it() {
    let shared = lit(vec![light(1, &[(1, 100.0), (2, 40.0)])])
        .apply(Command::Patch(PatchEdit::Address(InstrumentId(2), 1, 1)))
        .apply(GO)
        .apply(tick(4.0));
    assert_eq!(shared.universes()[&1][0], 255);
    let removed = shared.apply(remove(1));
    assert_eq!(removed.universes()[&1][0], 102);
    assert_eq!(removed.apply(Command::Undo).universes()[&1][0], 255);
}

#[test]
fn a_universe_that_loses_its_last_instrument_leaves_the_levels() {
    let moved = |id, address| Command::Patch(PatchEdit::Address(InstrumentId(id), 2, address));
    let workspace = lit(Vec::new()).apply(moved(1, 1));
    assert_eq!(
        workspace.universes().keys().copied().collect::<Vec<_>>(),
        [1, 2]
    );
    let emptied = workspace.apply(moved(2, 2));
    assert_eq!(emptied.universes().keys().copied().collect::<Vec<_>>(), [2]);
    let undone = emptied.apply(Command::Undo);
    assert_eq!(
        undone.universes().keys().copied().collect::<Vec<_>>(),
        [1, 2]
    );
    assert!(
        lit(Vec::new())
            .apply(remove(1))
            .apply(remove(2))
            .universes()
            .is_empty()
    );
}

#[test]
fn an_edit_after_an_undo_is_a_change_of_its_own() {
    let undone = lit(Vec::new()).apply(rename("A")).apply(Command::Undo);
    let renamed = undone.apply(rename("B"));
    assert_eq!(names(&renamed), ["B", "2"]);
    let back = renamed.apply(Command::Undo);
    assert_eq!(names(&back), ["1", "2"]);
    assert_eq!(names(&back.apply(Command::Redo)), ["B", "2"]);
}

#[test]
fn moving_an_instrument_back_to_its_address_in_a_row_leaves_no_change_to_undo() {
    let added = lit(Vec::new()).apply(Command::Patch(PatchEdit::Add));
    let address =
        |universe, address| Command::Patch(PatchEdit::Address(InstrumentId(3), universe, address));
    let moved = added.clone().apply(address(2, 5)).apply(address(1, 3));
    assert_eq!(moved.patch(), added.patch());
    assert_eq!(moved.apply(Command::Undo).patch().len(), 2);
}
