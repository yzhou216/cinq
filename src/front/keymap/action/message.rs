// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Message that an action sends, with the count typed before its keys

use super::Action;
use crate::{
    back::Place,
    front::{
        Caret, Focus, Message,
        message::{Direction, Fold, Height, Page},
    },
};

impl Action {
    pub fn message(self, count: Option<usize>) -> Message {
        let times = count.unwrap_or(1);
        let step = isize::try_from(times).unwrap_or(isize::MAX);
        match self {
            Action::Go => Message::Go,
            Action::Panic => Message::Panic,
            Action::Standby => Message::StandbySelected,
            Action::Cancel => Message::Cancel,
            Action::Next => Message::Step(step),
            Action::Previous => Message::Step(-step),
            Action::First => Message::Row(times),
            Action::Last => Message::Row(count.unwrap_or(usize::MAX)),
            Action::HalfPageDown => Message::Page(Page::HalfDown, count),
            Action::HalfPageUp => Message::Page(Page::HalfUp, count),
            Action::PageDown => Message::Page(Page::WholeDown, count),
            Action::PageUp => Message::Page(Page::WholeUp, count),
            Action::ScrollDown => Message::Scroll(step),
            Action::ScrollUp => Message::Scroll(-step),
            Action::TopRow => Message::InView(Height::Top, count),
            Action::MiddleRow => Message::InView(Height::Middle, count),
            Action::BottomRow => Message::InView(Height::Bottom, count),
            Action::RowToMiddle => Message::Place(Height::Middle, count),
            Action::RowToTop => Message::Place(Height::Top, count),
            Action::RowToBottom => Message::Place(Height::Bottom, count),
            Action::Collapse => Message::Fold(Fold::Close),
            Action::Expand => Message::Fold(Fold::Open),
            Action::ToggleGroup => Message::Fold(Fold::Toggle),
            Action::CollapseAll => Message::Fold(Fold::CloseAll),
            Action::ExpandAll => Message::Fold(Fold::OpenAll),
            Action::NextList => Message::StepList(step),
            Action::PreviousList => Message::StepList(-step),
            Action::NextTab => count.map_or(Message::StepTab(1), Message::ShowTab),
            Action::PreviousTab => Message::StepTab(-step),
            Action::Back => Message::Back(times),
            Action::Forward => Message::Forward(times),
            Action::Search => Message::Search(Direction::Forward),
            Action::SearchBackward => Message::Search(Direction::Backward),
            Action::NextMatch => Message::SearchStep(step),
            Action::PreviousMatch => Message::SearchStep(-step),
            Action::Edit => Message::Focus(Focus::Name(Caret::End)),
            Action::EditStart => Message::Focus(Focus::Name(Caret::Start)),
            Action::ChangeName => Message::Focus(Focus::Name(Caret::All)),
            Action::NextField => Message::Focus(Focus::Next),
            Action::PreviousField => Message::Focus(Focus::Previous),
            Action::Hint => Message::Hint,
            Action::Pick | Action::CloseMenu => Message::Nothing,
            Action::AddBelow => Message::Add(Place::After, times),
            Action::AddAbove => Message::Add(Place::Before, times),
            Action::Cut => Message::Cut(times),
            Action::Copy => Message::Copy(times),
            Action::PasteBelow => Message::Paste(Place::After, times),
            Action::PasteAbove => Message::Paste(Place::Before, times),
            Action::Delete => Message::Delete(times),
            Action::MoveDown => Message::Move(step),
            Action::MoveUp => Message::Move(-step),
            Action::Indent => Message::Indent(times),
            Action::Outdent => Message::Outdent(times),
            Action::Undo => Message::Undo(times),
            Action::Redo => Message::Redo(times),
            Action::Open => Message::Open,
            Action::Save => Message::Save,
            Action::SaveAs => Message::SaveAs,
            Action::Fullscreen => Message::ToggleFullscreen,
            Action::Help => Message::ToggleHelp,
            Action::CloseHelp => Message::CloseHelp,
        }
    }

    /// Returns whether the action edits the show or fills the clipboard,
    /// which the stage window leaves to the main window: the operator cannot
    /// see the cue list from there, so a key held down by mistake would change
    /// cues out of sight
    fn edits_the_show(self) -> bool {
        matches!(
            self,
            Action::AddBelow
                | Action::AddAbove
                | Action::Cut
                | Action::Copy
                | Action::PasteBelow
                | Action::PasteAbove
                | Action::Delete
                | Action::MoveDown
                | Action::MoveUp
                | Action::Indent
                | Action::Outdent
                | Action::Undo
                | Action::Redo
        )
    }

    /// Returns whether the action changes the show, as the keys of editing
    /// and naming a cue and those of [`Action::edits_the_show`] do, which
    /// show mode locks, but for copying and undoing
    pub fn changes_the_show(self) -> bool {
        self.edits_the_show()
            || matches!(self, Action::Edit | Action::EditStart | Action::ChangeName)
    }

    /// Returns whether a key of the action does nothing while the stage
    /// window has the keyboard, which leaves to the main window the keys that
    /// change the show and those that open its search line, the help page, or
    /// hint mode, all of which the operator could not see work from there
    pub fn stays_in_main_window(self) -> bool {
        self.changes_the_show()
            || matches!(
                self,
                Action::Search | Action::SearchBackward | Action::Help | Action::Hint
            )
    }
}
