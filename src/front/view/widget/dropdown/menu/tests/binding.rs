// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn keys_move_pick_close_or_wait_as_the_keymap_binds_them() {
    let (none, ctrl) = (Modifiers::empty(), Modifiers::CTRL);
    let cases = [
        (Keymap::default(), letter("n"), ctrl, Reply::Step(1)),
        (Keymap::default(), letter("p"), ctrl, Reply::Step(-1)),
        (
            Keymap::default(),
            named(Named::ArrowDown),
            none,
            Reply::Step(1),
        ),
        (Keymap::default(), letter("k"), none, Reply::Step(-1)),
        (Keymap::default(), named(Named::Enter), none, Reply::Pick),
        (Keymap::default(), letter("y"), ctrl, Reply::Pick),
        (Keymap::default(), letter("e"), ctrl, Reply::Dismiss),
        (Keymap::default(), letter("c"), ctrl, Reply::Dismiss),
        (desk(""), letter("c"), ctrl, Reply::Keep),
        (
            desk("close_menu = \"F4\""),
            named(Named::F4),
            none,
            Reply::Dismiss,
        ),
        (Keymap::default(), letter("y"), none, Reply::Keep),
        (Keymap::default(), named(Named::Escape), none, Reply::Close),
        (Keymap::default(), named(Named::Space), none, Reply::Close),
        (Keymap::default(), named(Named::F1), none, Reply::Pass),
        (Keymap::default(), letter("?"), none, Reply::Pass),
        (Keymap::default(), letter("q"), none, Reply::Keep),
        (Keymap::default(), letter("n"), none, Reply::Keep),
        (Keymap::default(), letter("d"), none, Reply::Keep),
        (Keymap::default(), letter("o"), ctrl, Reply::Keep),
        (Keymap::default(), letter("i"), ctrl, Reply::Keep),
        (Keymap::default(), letter("d"), ctrl, Reply::Keep),
        (
            Keymap::default(),
            named(Named::PageDown),
            none,
            Reply::Page(1),
        ),
        (Keymap::default(), letter("f"), ctrl, Reply::Page(1)),
        (Keymap::default(), letter("b"), ctrl, Reply::Page(-1)),
        (Keymap::default(), named(Named::Home), none, Reply::First),
        (Keymap::default(), named(Named::End), none, Reply::Last),
        (Keymap::default(), letter("G"), none, Reply::Last),
        (Keymap::default(), named(Named::Home), ctrl, Reply::First),
        (Keymap::default(), named(Named::F5), none, Reply::Keep),
    ];
    cases
        .into_iter()
        .for_each(|(keymap, key, modifiers, expected)| {
            let got = reply(&keymap, &key, Press::from_key(&key, modifiers));
            assert_eq!(got, expected, "{} {modifiers:?} {key:?}", keymap.name());
        });
}

#[test]
fn highlight_stays_put_past_either_end() {
    assert_eq!(step(None, -1, 3), Some(0));
    assert_eq!(step(Some(1), 1, 3), Some(2));
    assert_eq!(step(Some(2), 1, 3), Some(2));
    assert_eq!(step(Some(0), -1, 3), Some(0));
    assert_eq!(step(Some(0), 1, 0), None);
}

#[test]
fn enter_picks_the_highlight_and_go_closes_the_menu_without_keeping_its_key() {
    assert_eq!(pressed(&[named(Named::Enter)]), closed(true, Some(1)));
    assert_eq!(
        pressed(&[letter("j"), named(Named::Enter)]),
        closed(true, Some(2))
    );
    assert_eq!(pressed(&[named(Named::Space)]), closed(false, None));
    // Escape closes the same way and acts as Panic
    assert_eq!(pressed(&[named(Named::Escape)]), closed(false, None));
    assert_eq!(pressed(&[letter("d")]), kept_open(true));
}

#[test]
fn help_acts_through_the_menu_and_leaves_it_open_on_its_row() {
    let help = named(Named::F1);
    assert_eq!(pressed(std::slice::from_ref(&help)), kept_open(false));
    let highlight = outcome(|choice, shell| {
        [letter("j"), help.clone()]
            .iter()
            .for_each(|key| type_key(choice, key, Modifiers::empty(), shell));
        assert_eq!(choice.shared.highlight.get(), Some(1));
    });
    assert!(highlight.open);
}
