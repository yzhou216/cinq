// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::front::warnings::warnings;

const ID: InstrumentId = InstrumentId(1);

const NO_ADDRESS: &str = "The light patch has no address left for another instrument";

/// Returns the interface with an instrument in the patch and a light cue
/// after cue 1, which the second of the pair names
fn lit() -> (App, CueId) {
    let app = show(Some(CUE));
    let workspace = app
        .workspace
        .apply(Command::Add {
            list: 0,
            kind: Kind::Light,
            at: Place::After(CUE),
            count: 1,
        })
        .apply(Command::Patch(PatchEdit::Add));
    let cue = workspace.lists()[0].cues[1].id;
    (App { workspace, ..app }, cue)
}

fn leaving(app: App, setting: Setting, text: &str) -> App {
    after(
        typed_setting(app, setting, text),
        [Message::Focus(Focus::Next)],
    )
}

fn level(app: &App, cue: CueId) -> Option<f32> {
    app.workspace.cue(cue)?.lights.get(&ID).copied()
}

#[test]
fn a_light_level_out_of_range_or_no_number_stays_out_and_tells_the_range() {
    let (_, cue) = lit();
    ["100.5", "-1", "NaN", "inf", "1e3", "abc", "5 0", "%%"]
        .into_iter()
        .for_each(|text| {
            let left = leaving(lit().0, Setting::Light(cue, ID), text);
            assert_eq!(level(&left, cue), None, "{text}");
            assert_eq!(
                left.notices.unapplied.as_deref(),
                Some("Not applied: 0 to 100, or empty for unchanged"),
                "{text}"
            );
        });
}

#[test]
fn a_light_level_at_the_ends_applies_and_an_empty_field_takes_it_away() {
    let (app, cue) = lit();
    [("100", 100.0), ("0", 0.0), ("100%", 100.0), (" 0.5 ", 0.5)]
        .into_iter()
        .for_each(|(text, level_is)| {
            let left = leaving(lit().0, Setting::Light(cue, ID), text);
            assert_eq!(level(&left, cue), Some(level_is), "{text}");
            assert_eq!(left.notices.unapplied, None, "{text}");
        });
    let set = leaving(app, Setting::Light(cue, ID), "50");
    assert_eq!(level(&leaving(set, Setting::Light(cue, ID), ""), cue), None);
}

#[test]
fn an_address_out_of_range_stays_out_and_tells_the_range() {
    [
        "", "0", "513", "0/1", "32769/1", "1/0", "-1/5", "2/", "2/3/4", "x",
    ]
    .into_iter()
    .for_each(|text| {
        let left = leaving(lit().0, Setting::Address(ID), text);
        assert_eq!(left.workspace.patch(), lit().0.workspace.patch(), "{text}");
        assert_eq!(
            left.notices.unapplied.as_deref(),
            Some("Not applied: 1 to 512, or 2/12 in a universe from 1 to 32768"),
            "{text}"
        );
    });
}

#[test]
fn removing_an_instrument_that_a_cue_names_adds_a_warning_and_undo_takes_it_away() {
    let (app, cue) = lit();
    let named = after(
        leaving(app, Setting::Light(cue, ID), "50"),
        [Message::Select(cue)],
    );
    let base = warnings(&named);
    let removed = after(named, [Message::Patch(PatchEdit::Remove(ID))]);
    assert_eq!(warnings(&removed), base + 1);
    let undone = after(removed, [Message::Undo(1)]);
    assert_eq!(warnings(&undone), base);
    assert_eq!(level(&undone, cue), Some(50.0));
}

#[test]
fn an_instrument_removed_with_its_address_half_typed_leaves_nothing_to_apply() {
    let (app, _) = lit();
    let typed = typed_setting(app, Setting::Address(ID), "2/5");
    let removed = after(typed, [Message::Patch(PatchEdit::Remove(ID))]);
    assert!(removed.workspace.patch().is_empty());
    assert_eq!(removed.typing.typed(), None);
    assert_eq!(removed.notices.unapplied, None);
    let undone = after(removed, [Message::Undo(1)]);
    assert_eq!(undone.workspace.patch().len(), 1);
}
#[test]
fn an_instrument_that_show_mode_refuses_tells_that_show_mode_does() {
    let app = show(None);
    let locked = App {
        workspace: app.workspace.apply(Command::ShowMode(true)),
        ..app
    };
    let pressed = after(locked, [Message::Patch(PatchEdit::Add)]);
    assert!(pressed.workspace.patch().is_empty());
    assert_eq!(pressed.notices.remark, Some("Leave show mode to edit"));
}

#[test]
fn an_instrument_refused_for_want_of_an_identity_tells_so() {
    let (app, cue) = lit();
    let named = App {
        workspace: app
            .workspace
            .apply(Command::Patch(PatchEdit::Remove(ID)))
            .apply(Command::Edit(
                cue,
                Edit::Light(InstrumentId(u32::MAX), Some(50.0)),
            )),
        ..app
    };
    let pressed = after(named, [Message::Patch(PatchEdit::Add)]);
    assert!(pressed.workspace.patch().is_empty());
    assert_eq!(
        pressed.notices.remark,
        Some("The light patch has no identity left for another instrument")
    );
}

#[test]
fn an_instrument_refused_for_want_of_an_address_tells_so() {
    let (app, _) = lit();
    let last = App {
        workspace: app
            .workspace
            .apply(Command::Patch(PatchEdit::Address(ID, 32_768, 512))),
        ..app
    };
    let pressed = after(last, [Message::Patch(PatchEdit::Add)]);
    assert_eq!(pressed.workspace.patch().len(), 1);
    assert_eq!(pressed.notices.remark, Some(NO_ADDRESS));
}
