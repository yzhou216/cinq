// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Returns the interface with the outputs shown after list 2, cue 21 selected
fn outputs_after_list_two() -> App {
    after(
        show(cue(3)),
        [Message::Select(CueId(21)), Message::ShowOutputs],
    )
}

#[test]
fn going_back_from_the_outputs_returns_to_the_cue_list_that_showed_before() {
    let back = after(outputs_after_list_two(), [Message::Back(1)]);
    assert!(!back.navigation.outputs_shown());
    assert_eq!(place(&back), (1, cue(21)));
    let back = after(back, [Message::Back(1)]);
    assert_eq!(place(&back), (0, cue(3)));
    let switched = after(show(cue(3)), [Message::ShowOutputs, Message::SwitchList(1)]);
    assert!(!switched.navigation.outputs_shown());
    let back = after(switched, [Message::Back(1)]);
    assert!(back.navigation.outputs_shown());
    let back = after(back, [Message::Back(1)]);
    assert_eq!(place(&back), (0, cue(3)));
}

#[test]
fn warning_about_an_output_shows_the_outputs_with_it_selected() {
    let added = after(
        show(None),
        [Message::ShowOutputs, Message::Add(Place::After, 1)],
    );
    let back = after(added, [Message::StepList(-1)]);
    assert!(!back.navigation.outputs_shown());
    let inspected = after(back, [Message::InspectOutput(OutputId(2))]);
    assert!(inspected.navigation.outputs_shown());
    assert_eq!(inspected.navigation.output(), Some(OutputId(2)));
}

#[test]
fn leaving_the_outputs_for_the_list_that_showed_keeps_its_selected_cue() {
    let previous = after(outputs_after_list_two(), [Message::StepList(-1)]);
    assert!(!previous.navigation.outputs_shown());
    assert_eq!(place(&previous), (1, cue(21)));
    let sidebar = after(outputs_after_list_two(), [Message::SwitchList(1)]);
    assert_eq!(place(&sidebar), (1, cue(21)));
}

#[test]
fn leaving_the_outputs_for_another_list_selects_its_standby_cue() {
    let other = after(outputs_after_list_two(), [Message::SwitchList(0)]);
    assert_eq!(
        other.navigation.selected(),
        other.workspace.lists()[0].standby
    );
    let standing = after(show(cue(3)), [Message::SwitchList(0)]);
    assert_eq!(
        standing.navigation.selected(),
        standing.workspace.lists()[0].standby,
        "switching to the list that shows still selects standby"
    );
}

#[test]
fn a_list_past_the_last_is_left_alone() {
    let app = after(show(cue(3)), [Message::SwitchList(2)]);
    assert_eq!(place(&app), (0, cue(3)));
}
