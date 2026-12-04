// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod leaving;

use super::super::{
    after,
    history::{cue, place},
    output_editing::names,
    show,
};
use crate::{
    back::{CueId, OutputId, Place},
    front::{
        App, Direction, Message, Report,
        keymap::Action,
        message::{Height, LineKey, Page, Spot},
    },
};

#[test]
fn outputs_lie_past_the_last_cue_list_and_back() {
    let shown = after(show(cue(1)), [Message::StepList(1), Message::StepList(1)]);
    assert!(shown.navigation.outputs_shown());
    assert_eq!(shown.navigation.output(), Some(OutputId(1)));
    let past = after(shown, [Message::StepList(1)]);
    assert!(
        past.navigation.outputs_shown(),
        "nothing lies past the outputs"
    );
    let back = after(past, [Message::StepList(-1)]);
    assert!(!back.navigation.outputs_shown());
    assert_eq!(back.navigation.list(), 1);
}

#[test]
fn keys_of_cues_add_move_and_delete_outputs_while_they_show() {
    let added = after(
        show(None),
        [
            Message::ShowOutputs,
            Message::Add(Place::After, 1),
            Message::Add(Place::Before, 1),
        ],
    );
    assert_eq!(names(&added), ["Main", "Output 2", "Output 1"]);
    assert_eq!(
        added.navigation.output(),
        Some(OutputId(3)),
        "the new output shows"
    );
    assert_eq!(added.workspace.cues().count(), 14, "no cue is added");
    let moved = after(added, [Message::Move(-1)]);
    assert_eq!(names(&moved), ["Output 2", "Main", "Output 1"]);
    let deleted = after(moved, [Message::Delete(1)]);
    assert_eq!(names(&deleted), ["Main", "Output 1"]);
    assert_eq!(
        deleted.navigation.output(),
        Some(OutputId(1)),
        "the next output shows"
    );
}

/// Returns what a message for the rows could change in a cue list that is out
/// of sight
fn cue_list(app: &App) -> String {
    let lists: Vec<_> = app
        .workspace
        .lists()
        .iter()
        .map(|list| {
            (
                list.standby,
                list.cues.iter().map(|cue| cue.id).collect::<Vec<_>>(),
            )
        })
        .collect();
    format!(
        "{lists:?} {} {:?} {:?}",
        app.navigation.list(),
        app.navigation.selected(),
        app.navigation.tab()
    )
}

#[test]
fn no_message_for_rows_reaches_the_cue_list_while_the_outputs_show() {
    let rows = [
        Message::Step(1),
        Message::Row(2),
        Message::Page(Page::HalfDown, None),
        Message::Report(Report::Landed {
            from: Spot::Cue(CueId(3)),
            row: 5,
        }),
        Message::Scroll(2),
        Message::InView(Height::Top, None),
        Message::Report(Report::Reached {
            from: Spot::Cue(CueId(3)),
            row: 5,
        }),
        Message::Place(Height::Middle, None),
        Message::StandbySelected,
        Message::StepTab(1),
        Message::ShowTab(2),
        Message::Add(Place::After, 2),
        Message::Move(1),
        Message::Copy(2),
        Message::Cut(2),
        Message::Paste(Place::Before, 2),
        Message::Delete(2),
        Message::Across(Action::Delete, Action::Next, None),
        Message::Search(Direction::Forward),
        Message::Searching("a".to_owned()),
        Message::SearchKey(LineKey::Older),
        Message::SearchAccepted,
        Message::SearchStep(1),
    ];
    let shown = || after(show(cue(3)), [Message::ShowOutputs]);
    let before = cue_list(&shown());
    rows.into_iter().for_each(|message| {
        assert!(message.acts_on_rows(), "{message:?}");
        let app = shown().handled(message.clone()).0;
        assert!(app.navigation.outputs_shown(), "{message:?}");
        assert_eq!(cue_list(&app), before, "{message:?}");
    });
}
