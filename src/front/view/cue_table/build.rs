// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tables that make up the cue list, and the list that scrolls them under
//! its header

use std::rc::Rc;

use iced::{
    Element, Fill, padding,
    widget::{column, container, rule, scrollable, table, text},
};

use super::{
    CELL_PADDING, ROW_PADDING, ROW_SEPARATOR, SCROLL_BAR, SEPARATOR,
    cells::{Header, Names, table_column},
    fitting::{Fitted, fitting},
    heights::heights,
    layout::Layout,
    rows::Rows,
};
use crate::{
    back::{Cue, OutputId},
    front::{
        App, Message, faults,
        keymap::Action,
        view::{CUES, SELECTED, marked_row},
    },
};

pub(super) fn list<'a>(app: &'a App, room: f32, virtual_from: usize) -> Element<'a, Message> {
    let layout = Rc::new(Layout::of(&app.workspace, app.current()));
    let fitting = fitting(app, &layout, room);
    let names = Names::of(&fitting);
    // The header holds no cue, so that no cell reads which outputs fail
    let header = table_of(
        app,
        &layout,
        &fitting,
        names,
        &Rc::default(),
        Header::Titled,
        Vec::new(),
    )
    .padding_y(ROW_PADDING);
    let rows = if app.current().cues.is_empty() {
        empty(app)
    } else {
        rows(app, &layout, &fitting, names, room, virtual_from)
    };
    scrolling(header, rows, CUES)
}

/// Returns the rows of the cues, which build only those near the window
/// where the list holds `virtual_from` cues or more, and whole otherwise
fn rows<'a>(
    app: &'a App,
    layout: &Rc<Layout<'a>>,
    fitting: &[Fitted],
    names: Names,
    room: f32,
    virtual_from: usize,
) -> Element<'a, Message> {
    let selected = app.navigation.selected().and_then(|id| layout.row_of(id));
    let failing: Rc<[OutputId]> = faults::failing(app).into();
    // The prediction gives way in a list too narrow for its columns, which builds whole
    let heights = (layout.count() >= virtual_from)
        .then(|| heights(app, layout, fitting, room, names))
        .flatten();
    match heights {
        Some(heights) => {
            let (layout, fitting) = (Rc::clone(layout), fitting.to_vec());
            Rows::new(heights, selected, SELECTED, move |range, above| {
                table_of(
                    app,
                    &layout,
                    &fitting,
                    names,
                    &failing,
                    Header::Spacer(above),
                    layout.rows_in(range),
                )
                .padding_y(0)
                .into()
            })
            .into()
        }
        None => {
            let rows = table_of(
                app,
                layout,
                fitting,
                names,
                &failing,
                Header::Blank,
                layout.rows(),
            );
            marked_row(rows.padding_y(0), fitting.len(), selected, SELECTED)
        }
    }
}

/// Returns the table of `cues` in the columns of `fitting`, whose first row is
/// the `header`
pub(super) fn table_of<'a>(
    app: &'a App,
    layout: &Rc<Layout<'a>>,
    fitting: &[Fitted],
    names: Names,
    failing: &Rc<[OutputId]>,
    header: Header,
    cues: Vec<&'a Cue>,
) -> table::Table<'a, Message> {
    let columns = fitting.iter().map(|&(column, width)| {
        table_column(
            app,
            column,
            width,
            header,
            names,
            Rc::clone(failing),
            Rc::clone(layout),
        )
    });
    table::table(columns, cues)
        .padding_x(CELL_PADDING)
        .separator_x(SEPARATOR)
        .separator_y(ROW_SEPARATOR)
}

/// Returns the `header` above the `rows`, which alone scroll in the
/// scrollable `id`, whose bar takes the width that both leave free
pub(in crate::front::view) fn scrolling<'a>(
    header: impl Into<Element<'a, Message>>,
    rows: impl Into<Element<'a, Message>>,
    id: &'static str,
) -> Element<'a, Message> {
    let free = padding::right(SCROLL_BAR);
    column![
        container(header).padding(free),
        rule::horizontal(1),
        scrollable(container(rows).padding(free))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new()
                    .width(SCROLL_BAR)
                    .scroller_width(SCROLL_BAR),
            ))
            .id(id)
            .height(Fill),
    ]
    .into()
}

fn empty(app: &App) -> Element<'_, Message> {
    let hint = match app.config.keymap.key(Action::AddBelow) {
        // Cues added here would not be those of the show that failed to open
        _ if app.problems.open_failed && app.problems.file.is_some() => {
            "The show could not be opened.  See the warning in the sidebar.".to_owned()
        }
        _ if !app.editable() => "No cues yet.  Leave show mode to add one.".to_owned(),
        Some(keys) => format!("No cues yet.  Press {keys} or Add cue to add one."),
        None => "No cues yet.  Press Add cue to add one.".to_owned(),
    };
    container(text(hint))
        .padding([ROW_PADDING, CELL_PADDING])
        .into()
}
