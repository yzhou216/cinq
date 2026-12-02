// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Columns of the cue list, and the cell that each draws for a cue

use std::rc::Rc;

use iced::{
    Element, Fill, Length, padding,
    widget::{container, mouse_area, radio, space, table, text, text::Wrapping},
};

use super::{
    ROW_PADDING,
    columns::{Column, Line, Look, counted, shown_lines},
    layout::Layout,
    name,
};
use crate::{
    back::{Cue, OutputId},
    front::{App, Message, faults},
};

/// Returns the text of the name of `cue`, which ends with the count of the
/// cues that a collapsed group holds where the list has no room for the Target
/// column
pub(super) fn name_text(app: &App, layout: &Layout, cue: &Cue, counting: bool) -> String {
    let count = counted(&app.workspace, &layout.groups, cue).filter(|_| counting);
    Column::Name.text(&app.workspace, &layout.groups, layout.known(), cue)
        + &count.unwrap_or_default()
}

/// Returns the lines of the State column of `cue`, where `failing` are the
/// outputs that fail
pub(super) fn state_lines(
    app: &App,
    layout: &Layout,
    cue: &Cue,
    failing: &[OutputId],
) -> Vec<Line> {
    let look = Look::default()
        .with_next(layout.is_next(cue))
        .with_failing(failing)
        .with_unreached(&app.problems.network_failed)
        .with_selected(app.navigation.selected() == Some(cue.id))
        .with_patched(&layout.known().patched)
        .with_running(&layout.known().running);
    shown_lines(&app.workspace, &layout.groups, cue, look)
}

/// Returns `content` as text that breaks a word too wide for its column
/// rather than draws it over the next column
pub(super) fn broken<'a>(content: impl text::IntoFragment<'a>) -> text::Text<'a> {
    text(content).wrapping(Wrapping::WordOrGlyph)
}

/// What the first row of a table of cues holds
#[derive(Clone, Copy)]
pub(super) enum Header {
    /// The titles of the columns
    Titled,
    /// Nothing, which takes no height
    Blank,
    /// Nothing, as tall as the rows that the table leaves out above its own
    Spacer(f32),
}

pub(super) fn table_column<'a>(
    app: &'a App,
    column: Column,
    width: Option<f32>,
    header: Header,
    counting: bool,
    layout: Rc<Layout<'a>>,
) -> table::Column<'a, 'a, &'a Cue, Message> {
    let header: Element<'a, Message> = match header {
        Header::Titled => text(column.title()).into(),
        Header::Blank => space().into(),
        Header::Spacer(height) => space().height(height).into(),
    };
    table::column(header, move |cue| cell(app, column, cue, counting, &layout))
        .width(width.map_or(Fill, Length::Fixed))
}

/// Returns the cell of `cue` in `column`, padded inside rather than by the
/// table, so that a click anywhere in it selects the cue, but on the mark of
/// a group, which flips it.  The cell of a name pads its parts itself, so that
/// the mark takes the height of the row.
fn cell<'a>(
    app: &'a App,
    column: Column,
    cue: &'a Cue,
    counting: bool,
    layout: &Layout,
) -> Element<'a, Message> {
    let groups = &layout.groups;
    let vertical = padding::vertical(ROW_PADDING);
    let (content, padded): (Element<'a, Message>, _) = match column {
        Column::Name => (
            name::cell(
                cue,
                name_text(app, layout, cue, counting),
                layout.depth(cue),
                layout.gutter(),
            ),
            false,
        ),
        Column::Number => (
            radio(
                cue.number.clone(),
                cue.id,
                app.navigation.selected(),
                Message::Select,
            )
            .into(),
            true,
        ),
        Column::State => {
            let lines = state_lines(app, layout, cue, &faults::failing(app))
                .into_iter()
                .map(|(line, style)| broken(line).style(style).into());
            (iced::widget::column(lines).into(), true)
        }
        _ => (
            broken(column.text(&app.workspace, groups, layout.known(), cue)).into(),
            true,
        ),
    };
    let cell =
        container(content)
            .width(Fill)
            .padding(if padded { vertical } else { padding::all(0) });
    mouse_area(cell).on_press(Message::Select(cue.id)).into()
}
