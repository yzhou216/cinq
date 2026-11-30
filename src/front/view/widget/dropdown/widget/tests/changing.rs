// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::window::RedrawRequest;

use super::*;
use crate::front::view::widget::dropdown::testing::{moved, redrawn};

#[test]
fn a_click_beside_the_open_menu_closes_it_and_a_click_on_the_list_does_not_reopen_it() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    [(away(), false), (over(), true)]
        .into_iter()
        .for_each(|(cursor, captured)| {
            rig.send(&mut list, over(), &click());
            assert!(rig.is_open());
            let beside = rig.send(&mut list, cursor, &click());
            assert_eq!(beside.opens(), [false]);
            assert_eq!(beside.captured, captured);
            assert!(!rig.is_open());
        });
}

#[test]
fn options_listed_afresh_under_the_open_menu_leave_no_stale_highlight() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.send(&mut list, over(), &click());
    // The selected option moves to the end, and the highlight follows it
    let mut relisted = dropdown([3, 2, 1], Some(OPTIONS[0]), Message::Step, &keymap);
    let pick = rig.send(&mut relisted, away(), &tap(enter()));
    assert_eq!(pick.steps(), [1]);
    assert!(!rig.is_open());
}

#[test]
fn a_highlight_past_the_end_of_a_shorter_list_picks_nothing_and_closes_the_menu() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.send(&mut list, over(), &click());
    rig.send(&mut list, away(), &tap(letter("G")));
    let mut shorter = dropdown([1, 2], Some(1), Message::Step, &keymap);
    let pick = rig.send(&mut shorter, away(), &tap(enter()));
    assert!(pick.steps().is_empty());
    assert_eq!(pick.opens(), [false]);
    assert!(!rig.is_open());
}

#[test]
fn a_list_emptied_under_the_open_menu_has_nothing_to_move_to_or_pick() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    rig.send(&mut list, over(), &click());
    let mut emptied = dropdown(Vec::<isize>::new(), None, Message::Step, &keymap);
    [letter("j"), letter("G"), enter()]
        .into_iter()
        .for_each(|key| {
            let sent = rig.send(&mut emptied, away(), &tap(key));
            assert!(sent.steps().is_empty());
        });
    assert!(!rig.is_open());
}

#[test]
fn the_interface_hears_where_the_highlight_rests_until_the_menu_closes() {
    let keymap = Keymap::default();
    let tell = |row: Option<usize>| {
        Message::Step(row.map_or(-1, |row| isize::try_from(row).unwrap_or(-1)))
    };
    let mut list = list(&keymap).on_highlight(tell);
    let mut rig = Rig::new(&list);
    let open = rig.send(&mut list, over(), &click());
    assert_eq!(open.steps(), [0]);
    let down = rig.send(&mut list, away(), &tap(letter("j")));
    assert_eq!(down.steps(), [1]);
    let close = rig.send(&mut list, away(), &tap(Key::Named(Named::Escape)));
    assert_eq!(close.steps(), [-1]);
}

#[test]
fn list_redraws_when_the_pointer_comes_or_goes_and_not_otherwise() {
    let keymap = Keymap::default();
    let mut list = list(&keymap);
    let mut rig = Rig::new(&list);
    let at = Point::new(10.0, 10.0);
    let arrives = rig.send(&mut list, over(), &moved(at));
    assert_eq!(arrives.redraw, RedrawRequest::NextFrame);
    rig.send(&mut list, over(), &redrawn());
    let stays = rig.send(&mut list, over(), &moved(at));
    assert_eq!(stays.redraw, RedrawRequest::Wait);
    let leaves = rig.send(&mut list, away(), &moved(Point::new(500.0, 500.0)));
    assert_eq!(leaves.redraw, RedrawRequest::NextFrame);
}
