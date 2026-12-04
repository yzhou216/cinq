// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::front::fixtures::Field;

/// Reads a window as iced visits it: a field of the toolbar, the inspector
/// with two fields, and a field of the sidebar, the second field of the
/// inspector having the keyboard if `focused` names it
fn window(focused: Option<usize>) -> Vec<Slot> {
    let mut reading = Reading::new("inspector");
    let mut fields: Vec<Field> = (0..4).map(|at| Field::new(focused == Some(at))).collect();
    let [toolbar, first, second, sidebar] = &mut fields[..] else {
        unreachable!("the window has four fields")
    };
    reading.focusable(None, Rectangle::default(), toolbar);
    reading.container(Some(&Id::new("inspector")), Rectangle::default());
    reading.traverse(&mut |reading| {
        reading.focusable(None, Rectangle::default(), first);
        reading.focusable(None, Rectangle::default(), second);
    });
    reading.focusable(None, Rectangle::default(), sidebar);
    reading.slots
}

#[test]
fn the_fields_of_the_inspector_are_those_inside_its_container() {
    let inspector: Vec<_> = window(None).iter().map(|slot| slot.inspector).collect();
    assert_eq!(inspector, [false, true, true, false]);
}

#[test]
fn tab_from_no_field_goes_first_to_the_inspector_then_to_the_toolbar_and_the_sidebar() {
    let visited = |mut at: Option<usize>| {
        (0..5)
            .map(|_| {
                at = chosen(&window(at), Direction::Forward).filter(|&place| place < 4);
                at
            })
            .collect::<Vec<_>>()
    };
    // Places of the window: toolbar 0, inspector 1 and 2, sidebar 3, and
    // after the last field no field, which holds the place 4
    assert_eq!(
        visited(None),
        [Some(1), Some(2), Some(0), Some(3), None],
        "the round ends with no field, which the next Tab starts again from"
    );
}

#[test]
fn tab_past_the_last_field_and_shift_tab_before_the_first_leave_every_field() {
    assert_eq!(chosen(&window(Some(3)), Direction::Forward), Some(4));
    assert_eq!(chosen(&window(Some(1)), Direction::Backward), Some(4));
}

#[test]
fn shift_tab_goes_the_other_way_round_from_the_last_field() {
    assert_eq!(chosen(&window(None), Direction::Backward), Some(3));
    assert_eq!(chosen(&window(Some(3)), Direction::Backward), Some(0));
    assert_eq!(chosen(&window(Some(0)), Direction::Backward), Some(2));
    assert_eq!(chosen(&window(Some(2)), Direction::Backward), Some(1));
}

#[test]
fn a_window_with_no_field_has_none_to_move_to() {
    assert_eq!(chosen(&[], Direction::Forward), None);
}

#[test]
fn giving_focuses_one_field_and_takes_the_keyboard_from_the_rest() {
    let mut fields: Vec<Field> = (0..3).map(|_| Field::new(true)).collect();
    let mut giving = Giving {
        visited: 0,
        target: 1,
    };
    fields.iter_mut().for_each(|field| {
        Operation::<()>::focusable(&mut giving, None, Rectangle::default(), field);
    });
    let focused: Vec<_> = fields.iter().map(|field| field.focused).collect();
    assert_eq!(focused, [false, true, false]);
}

/// Returns the fields of a window as iced reads them: one of the toolbar,
/// `inspector` of the inspector, and one of the sidebar, with the keyboard
/// at the place `focused` in the order of the window, if any
fn grown(inspector: usize, focused: Option<usize>) -> Vec<Slot> {
    let slot = |at: usize, inspector: bool| Slot {
        inspector,
        focused: focused == Some(at),
    };
    std::iter::once(slot(0, false))
        .chain((1..=inspector).map(|at| slot(at, true)))
        .chain(std::iter::once(slot(inspector + 1, false)))
        .collect()
}

#[test]
fn tab_after_the_focused_field_vanished_starts_the_round_again() {
    // The last field of a cue of three holds the keyboard, then its kind
    // changes to one of a single field: nothing holds the keyboard now
    assert_eq!(chosen(&grown(3, Some(3)), Direction::Forward), Some(0));
    let changed = grown(1, None);
    assert_eq!(chosen(&changed, Direction::Forward), Some(1));
    assert_eq!(chosen(&changed, Direction::Backward), Some(2));
}

#[test]
fn tab_after_fields_appeared_goes_on_from_the_place_the_keyboard_kept() {
    // iced keeps the state of a widget by its place, so that the keyboard is
    // at the second field of the inspector before and after the kind grows it
    assert_eq!(chosen(&grown(2, Some(2)), Direction::Forward), Some(0));
    let changed = grown(4, Some(2));
    assert_eq!(chosen(&changed, Direction::Forward), Some(3));
    assert_eq!(chosen(&changed, Direction::Backward), Some(1));
}

#[test]
fn giving_a_place_that_vanished_between_the_two_operations_leaves_no_field_focused() {
    let mut fields: Vec<Field> = (0..3).map(|_| Field::new(true)).collect();
    let mut giving = Giving {
        visited: 0,
        target: 5,
    };
    fields.iter_mut().for_each(|field| {
        Operation::<()>::focusable(&mut giving, None, Rectangle::default(), field);
    });
    assert!(fields.iter().all(|field| !field.focused));
}
