// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn light_level_applies_once_its_field_is_left() {
    let id = InstrumentId(1);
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
    let app = App { workspace, ..app };
    let cue = app.workspace.lists()[0].cues[1].id;
    let lights = |app: &App| {
        app.workspace
            .cue(cue)
            .and_then(|cue| cue.lights.get(&id).copied())
    };
    let app = typed_setting(app, Setting::Light(cue, id), "80");
    assert_eq!(lights(&app), None);
    let left = after(app, [Message::Focus(Focus::Cues)]);
    assert_eq!(lights(&left), Some(80.0));
}

#[test]
fn address_applies_once_its_field_is_left_and_a_refused_text_keeps_the_old_one() {
    let id = InstrumentId(1);
    let app = App {
        workspace: show(None).workspace.apply(Command::Patch(PatchEdit::Add)),
        ..show(None)
    };
    let address = |app: &App| {
        app.workspace
            .patch()
            .iter()
            .find(|instrument| instrument.id == id)
            .map(|instrument| instrument.address_text())
    };
    let before = address(&app);
    assert_eq!(before.as_deref(), Some("1"));
    let typing = ["2", "2/", "2/5", "2/50", "2/500"]
        .into_iter()
        .fold(app, |app, text| {
            typed_setting(app, Setting::Address(id), text)
        });
    assert_eq!(address(&typing), before, "no prefix moves the dimmer");
    let left = after(typing, [Message::Focus(Focus::Cues)]);
    assert_eq!(address(&left).as_deref(), Some("2/500"));
    let refused = after(
        typed_setting(left, Setting::Address(id), "2/5000"),
        [Message::Focus(Focus::Cues)],
    );
    assert_eq!(address(&refused).as_deref(), Some("2/500"), "the old stays");
}

#[test]
fn adding_an_instrument_past_the_last_address_tells_why() {
    let id = InstrumentId(1);
    let one = || App {
        workspace: show(None).workspace.apply(Command::Patch(PatchEdit::Add)),
        ..show(None)
    };
    let added = after(one(), [Message::Patch(PatchEdit::Add)]);
    assert_eq!(added.workspace.patch().len(), 2);
    assert_eq!(added.notices.remark, None);
    let full = App {
        workspace: one()
            .workspace
            .apply(Command::Patch(PatchEdit::Address(id, 32_768, 512))),
        ..one()
    };
    let refused = after(full, [Message::Patch(PatchEdit::Add)]);
    assert_eq!(refused.workspace.patch().len(), 1);
    assert_eq!(
        refused.notices.remark,
        Some("The light patch has no address left for another instrument")
    );
}
