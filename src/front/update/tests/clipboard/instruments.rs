// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::{Edit, PatchEdit};

/// Returns a show with instruments of the `names`, which take identities
/// from one in that order, and light cue 1 setting those of the `lit`
/// identities to 50, or no cue where `lit` is empty.  The instruments come
/// first, since an instrument added takes no identity that a cue names.
fn lit_show(names: &[&str], lit: &[u32]) -> Workspace {
    let cues = if lit.is_empty() {
        Vec::new()
    } else {
        vec![Cue::new(CueId(1), "1", Kind::Light, "").build()]
    };
    let patched = names
        .iter()
        .zip(1..)
        .fold(fresh(cues), |workspace, (name, id)| {
            workspace
                .apply(Command::Patch(PatchEdit::Add))
                .apply(Command::Patch(PatchEdit::Name(
                    InstrumentId(id),
                    (*name).to_owned(),
                )))
        });
    lit.iter().fold(patched, |workspace, &id| {
        workspace.apply(Command::Edit(
            CueId(1),
            Edit::Light(InstrumentId(id), Some(50.0)),
        ))
    })
}

/// Returns the state after light cue 1 of a show of the instruments `from`
/// is copied and pasted into another show, one with those of the `names`
fn pasted_app(from: &[&str], lit: &[u32], names: &[&str]) -> App {
    let copied = after(
        App {
            workspace: lit_show(from, lit),
            navigation: Navigation::default().with_selected(Some(CueId(1))),
            ..App::default()
        },
        [Message::Copy(1)],
    );
    let elsewhere = App {
        workspace: lit_show(names, &[]),
        clipboard: Clipboard {
            show: copied.show.id().wrapping_add(1),
            ..copied.clipboard
        },
        navigation: copied.navigation.with_selected(None),
        ..copied
    };
    after(elsewhere, [Message::Paste(Place::After, 1)])
}

fn lights(app: &App) -> Vec<(u32, f32)> {
    app.workspace.lists()[0]
        .cues
        .iter()
        .flat_map(|cue| cue.lights.iter().map(|(id, level)| (id.0, *level)))
        .collect()
}

#[test]
fn a_paste_into_another_show_sets_the_instruments_of_the_same_names() {
    let app = pasted_app(&["Spot", "Wash"], &[1, 2], &["Wash", "Spot"]);
    assert_eq!(lights(&app), [(1, 50.0), (2, 50.0)]);
    let by_name = pasted_app(&["Spot", "Wash", "Cyc"], &[1, 3], &["Cyc", "Spot"]);
    assert_eq!(lights(&by_name), [(1, 50.0), (2, 50.0)]);
    assert_eq!(on_clipboard(&by_name), None);
}

#[test]
fn a_paste_into_another_show_drops_the_levels_of_instruments_without_a_namesake() {
    let app = pasted_app(&["Spot", "Wash"], &[1, 2], &["Foyer", "Wash"]);
    assert_eq!(lights(&app), [(2, 50.0)]);
    assert_eq!(
        on_clipboard(&app),
        Some(("Pasted 1 cue, dropped 1 level", true))
    );
    let none = pasted_app(&["Spot", "Wash"], &[1, 2], &["Foyer"]);
    assert_eq!(lights(&none), []);
    assert_eq!(
        on_clipboard(&none),
        Some(("Pasted 1 cue, dropped 2 levels", true))
    );
}

#[test]
fn a_paste_into_another_show_drops_the_levels_of_names_that_are_not_unique() {
    // Two instruments of one name in the other show, or in the first one
    let there = pasted_app(&["Spot"], &[1], &["Spot", "Spot"]);
    assert_eq!(lights(&there), []);
    let here = pasted_app(&["Spot", "Spot"], &[1, 2], &["Spot"]);
    assert_eq!(lights(&here), []);
    assert_eq!(
        on_clipboard(&here),
        Some(("Pasted 1 cue, dropped 2 levels", true))
    );
}

#[test]
#[ignore = "design choice for the owner, left: a cut light cue pasted back binds to an instrument added since that took the identity of the one it set"]
fn a_cut_light_cue_pasted_back_does_not_set_an_instrument_that_took_the_identity_of_another() {
    let app = App {
        workspace: lit_show(&["One", "Spot"], &[2]),
        navigation: Navigation::default().with_selected(Some(CueId(1))),
        ..App::default()
    };
    let pasted = after(
        app,
        [
            Message::Cut(1),
            Message::Patch(PatchEdit::Remove(InstrumentId(2))),
            Message::Patch(PatchEdit::Add),
            Message::Paste(Place::After, 1),
        ],
    );
    assert_eq!(pasted.workspace.patch()[1].to_string(), "2");
    assert_eq!(lights(&pasted), []);
}
