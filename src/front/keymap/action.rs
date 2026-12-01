// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Actions that keys can be bound to

mod classes;
mod description;
mod message;
mod places;

use strum::{EnumString, IntoStaticStr, VariantArray};

pub use description::Rows;

/// [`Action::VARIANTS`] lists every action in the order of the help page,
/// in the groups that a user of Vim scans: GO, Panic, and standby, then
/// moving, then editing, then the files and the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumString, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub enum Action {
    Go,
    Panic,
    Standby,
    Cancel,
    Next,
    Previous,
    First,
    Last,
    HalfPageDown,
    HalfPageUp,
    PageDown,
    PageUp,
    ScrollDown,
    ScrollUp,
    TopRow,
    MiddleRow,
    BottomRow,
    RowToMiddle,
    RowToTop,
    RowToBottom,
    Collapse,
    Expand,
    ToggleGroup,
    CollapseAll,
    ExpandAll,
    NextList,
    PreviousList,
    NextTab,
    PreviousTab,
    Back,
    Forward,
    Search,
    SearchBackward,
    NextMatch,
    PreviousMatch,
    Edit,
    EditStart,
    ChangeName,
    NextField,
    PreviousField,
    Hint,
    Pick,
    CloseMenu,
    AddBelow,
    AddAbove,
    Cut,
    Copy,
    PasteBelow,
    PasteAbove,
    Delete,
    MoveDown,
    MoveUp,
    Indent,
    Outdent,
    Undo,
    Redo,
    Open,
    Save,
    SaveAs,
    Fullscreen,
    Help,
    CloseHelp,
}

impl Action {
    /// Returns every action in the order of the help page and of the table
    /// of cinq(5), which is that of [`Action::VARIANTS`] except that the
    /// menu actions follow `Cancel`, where the keys that act in a menu sit
    /// together.  The variants keep them late, since the earlier of two
    /// actions that clash keeps the key, and a menu key must not take it
    /// from a move.
    pub fn listed() -> impl Iterator<Item = Action> {
        const MENU: [Action; 2] = [Action::Pick, Action::CloseMenu];
        Self::VARIANTS
            .iter()
            .copied()
            .filter(|action| !MENU.contains(action))
            .flat_map(|action| {
                let after: &[Action] = if action == Action::Cancel { &MENU } else { &[] };
                std::iter::once(action).chain(after.iter().copied())
            })
    }

    pub fn name(self) -> &'static str {
        self.into()
    }
}
