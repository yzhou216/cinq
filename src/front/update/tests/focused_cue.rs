// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use futures::{FutureExt, StreamExt};
use iced::{
    Rectangle, Task,
    advanced::widget::{Operation, operation::Outcome},
};
use iced_runtime::{Action, task::into_stream};

use super::{after, show};
use crate::{
    back::{CueId, Place},
    front::{
        App, Direction, Message,
        app::{Held, Keyboard},
        fixtures::Field,
    },
};

/// Returns the state with cue `id` selected and a closed list of its inspector
/// holding the keyboard, which lets the keys of undo and redo act
pub(in crate::front::update) fn held_at(id: u32) -> App {
    show(Some(CueId(id))).typing_changed(|typing| {
        typing.with_keyboard(Keyboard {
            held: Held {
                any: true,
                ..Held::default()
            },
            ..Keyboard::default()
        })
    })
}

/// Returns the state with cue 4 selected and a closed list holding the keyboard
fn held() -> App {
    held_at(4)
}

/// Runs the operations that `task` has ready against one field that has the
/// keyboard, and tells whether it still has it
pub(in crate::front::update) fn keeps_the_keyboard(task: Task<Message>) -> bool {
    let mut field = Field::new(true);
    let mut stream = into_stream(task).expect("the task has actions");
    while let Some(Some(action)) = stream.next().now_or_never() {
        if let Action::Widget(mut operation) = action {
            loop {
                operation.traverse(&mut |operation| {
                    operation.focusable(None, Rectangle::default(), &mut field);
                });
                match operation.finish() {
                    Outcome::Chain(next) => operation = next,
                    _ => break,
                }
            }
        }
    }
    field.focused
}

/// Returns whether `message` selected another cue, and whether the field
/// that had the keyboard still has it
fn acted(app: App, message: Message) -> (bool, bool) {
    let before = app.navigation.selected();
    let (app, task) = app.next(message);
    (
        app.navigation.selected() != before,
        keeps_the_keyboard(task),
    )
}

#[test]
fn a_cue_moved_under_its_field_is_still_the_selected_one_and_the_field_keeps_the_keyboard() {
    assert_eq!(acted(held(), Message::Move(1)), (false, true));
}

#[test]
fn a_delete_a_paste_or_an_undo_that_changes_the_cue_takes_the_keyboard_from_its_field() {
    let copied = after(held(), [Message::Copy(1)]);
    let added = after(held(), [Message::Add(Place::After, 1)]);
    assert_eq!(
        [
            acted(held(), Message::Delete(1)),
            acted(copied, Message::Paste(Place::After, 1)),
            acted(added, Message::Undo(1)),
        ],
        [(true, false); 3]
    );
}

#[test]
fn a_go_that_moves_the_selection_takes_the_keyboard_from_its_field() {
    assert_eq!(acted(held_at(1), Message::Go), (true, false));
}

#[test]
fn the_selection_that_follows_the_search_line_leaves_it_the_keyboard() {
    let searching = after(held(), [Message::Search(Direction::Forward)]);
    assert_eq!(
        acted(searching, Message::Searching("7".to_owned())),
        (true, true)
    );
}
