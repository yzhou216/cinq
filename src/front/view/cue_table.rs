// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cue list, one row per cue that the list shows, under a header that stays in
//! view
//!
//! A collapsed group takes the row of the cues that it holds, as a closed fold
//! takes one line in Vim, so that the rows drawn are those of
//! [`Groups::shown`], in order.  The selection only drives the inspector,
//! while the State column marks the standby cue that GO fires as NEXT, on the
//! row of the collapsed group that hides it where one does.  Widths are
//! counted in columns of the monospace font, of which a wide character such
//! as one of Chinese takes two, so that the header, a table of its own above
//! the rows that scroll, lines up with them.

mod build;
mod cells;
mod columns;
mod consts;
mod fitting;
mod heights;
mod layout;
mod name;
mod rows;
#[cfg(test)]
mod tests;

use iced::{Element, widget::responsive};

use super::faults;
use crate::{
    back::{Groups, Workspace},
    front::{App, Message},
};
use build::list;
pub(super) use build::scrolling;
use columns::Column;
use consts::{
    CELL_PADDING, FAILED_ROOM, INDENT, NAME_LEAST, NAME_MOST, ROW_SEPARATOR, SEPARATOR,
    STATE_LEAST, STATE_ROOM, TARGET_GROWN, TARGET_MOST, TARGET_ROOM, VIRTUAL_FROM,
};
pub(super) use consts::{CELL_SPACE, RADIO, ROW_PADDING, SCROLL_BAR};
use layout::Known;

/// Returns the texts of each cue of `groups` that a search matches, which are
/// those of the columns of the list apart from the waits and the state, which
/// change as the show runs
pub(in crate::front) fn searchable(workspace: &Workspace, groups: &Groups) -> Vec<Vec<String>> {
    use Column::{Action, Name, Number, Target, Then, Type};
    let known = Known::of(workspace);
    groups
        .list()
        .cues
        .iter()
        .map(|cue| {
            [Number, Type, Name, Target, Action, Then]
                .map(|column| column.text(workspace, groups, &known, cue))
                .to_vec()
        })
        .collect()
}

#[cfg(test)]
thread_local! {
    /// Fewest rows from which a test has the list build near the window only
    static LIMIT: std::cell::Cell<usize> = const { std::cell::Cell::new(VIRTUAL_FROM) };
}

fn virtual_from() -> usize {
    #[cfg(test)]
    {
        LIMIT.get()
    }
    #[cfg(not(test))]
    {
        VIRTUAL_FROM
    }
}

pub(super) fn view(app: &App) -> Element<'_, Message> {
    responsive(move |size| list(app, size.width - SCROLL_BAR, virtual_from())).into()
}
