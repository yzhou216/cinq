// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::front::{
    Message,
    message::{Direction, Fold},
};

#[test]
fn folding_actions_send_the_fold_they_name_whatever_the_count() {
    assert!(matches!(
        Action::Collapse.message(Some(4)),
        Message::Fold(Fold::Close)
    ));
    assert!(matches!(
        Action::Expand.message(None),
        Message::Fold(Fold::Open)
    ));
    assert!(matches!(
        Action::ToggleGroup.message(None),
        Message::Fold(Fold::Toggle)
    ));
    assert!(matches!(
        Action::CollapseAll.message(None),
        Message::Fold(Fold::CloseAll)
    ));
    assert!(matches!(
        Action::ExpandAll.message(None),
        Message::Fold(Fold::OpenAll)
    ));
}

#[test]
fn deleting_and_moving_take_the_count_and_the_menu_keys_send_nothing() {
    assert!(matches!(
        Action::Delete.message(Some(3)),
        Message::Delete(3)
    ));
    assert!(matches!(Action::Delete.message(None), Message::Delete(1)));
    assert!(matches!(
        Action::MoveDown.message(Some(2)),
        Message::Move(2)
    ));
    assert!(matches!(Action::MoveUp.message(Some(2)), Message::Move(-2)));
    assert!(matches!(Action::MoveUp.message(None), Message::Move(-1)));
    assert!(matches!(Action::Pick.message(Some(5)), Message::Nothing));
    assert!(matches!(Action::CloseMenu.message(None), Message::Nothing));
}

#[test]
fn searching_backward_asks_the_search_line_to_run_backward() {
    assert!(matches!(
        Action::SearchBackward.message(None),
        Message::Search(Direction::Backward)
    ));
    assert!(matches!(
        Action::Search.message(None),
        Message::Search(Direction::Forward)
    ));
}
