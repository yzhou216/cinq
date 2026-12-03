// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod generated;

use std::rc::Rc;

use iced::Size;

pub(in crate::front::view::cue_table) use self::generated::cues;
use super::heights;
use crate::{
    back::{Cue, OutputId},
    front::{
        faults,
        fixtures::app_of,
        view::{
            cue_table::{
                build::table_of,
                cells::{Header, Names},
                fitting::fitting,
                layout::Layout,
            },
            widget::probe::Rig,
        },
    },
    testing::fresh,
};

/// Widths of the list, from a narrow window to a wide one, some of whole
/// columns of the font and some not
const ROOMS: [f32; 6] = [420.0, 640.0, 777.3, 1024.0, 1111.1, 2400.0];

/// Top and height of each row
type Spans = Vec<[f32; 2]>;

/// Spans of the rows as they are worked out and as iced lays them out, and
/// the height of the table in both
type Compared = (Spans, Spans, [f32; 2]);

/// Returns, for each row of the list of `cues` in a room `room` wide, its top
/// and height as they are worked out and as iced lays them out, and the
/// height of the table in both, or none where the prediction gives way
fn compared(cues: Vec<Cue>, room: f32) -> Option<Compared> {
    let app = app_of(fresh(cues));
    let layout = Rc::new(Layout::of(&app.workspace, app.current()));
    let columns = fitting(&app, &layout, room);
    let names = Names::of(&columns);
    let failing: Rc<[OutputId]> = faults::failing(&app).into();
    let worked = heights(&app, &layout, &columns, room, names)?;
    let table = table_of(
        &app,
        &layout,
        &columns,
        names,
        &failing,
        Header::Blank,
        layout.rows(),
    )
    .padding_y(0);
    let rig = Rig::sized(table.into(), Size::new(room, f32::INFINITY));
    let root = rig.layout();
    // A row is as tall as its tallest cell, and lies where its cells do
    let laid = root
        .children()
        .skip(columns.len())
        .collect::<Vec<_>>()
        .chunks(columns.len())
        .map(|row| {
            [
                row[0].bounds().y,
                row.iter()
                    .map(|cell| cell.bounds().height)
                    .fold(0.0, f32::max),
            ]
        })
        .collect();
    let spans = (0..worked.count())
        .map(|row| {
            let (top, height) = worked.span(row).expect("a row in the list");
            [top, height]
        })
        .collect();
    Some((spans, laid, [worked.total(), root.bounds().height]))
}

/// Checks that the rows lie where iced lays them out, to the last bit, since
/// a text that lies a hair from a pixel boundary is drawn a pixel off when
/// its top rounds the other way
fn check(count: u32, groups: bool) {
    let compared_rooms: usize = ROOMS
        .iter()
        .filter_map(|&room| {
            let (worked, laid, [total, height]) = compared(cues(count, groups), room)?;
            assert_eq!(worked.len(), laid.len());
            worked
                .iter()
                .zip(&laid)
                .enumerate()
                .for_each(|(row, (a, b))| {
                    assert_eq!(
                        a, b,
                        "row {row} in {room}: worked out {a:?}, laid out {b:?}"
                    );
                });
            assert_eq!(total, height, "table in {room}");
            Some(())
        })
        .count();
    assert!(
        compared_rooms >= ROOMS.len() / 2,
        "only {compared_rooms} rooms were compared"
    );
}

#[test]
fn heights_worked_out_are_those_laid_out_in_a_list_with_groups() {
    check(220, true);
}

#[test]
fn heights_worked_out_are_those_laid_out_in_a_list_without_a_group() {
    check(220, false);
}

#[test]
fn rows_of_the_list_take_more_than_one_line_in_the_test() {
    // Else the tests above would hold for any prediction of one line each
    let (worked, ..) = compared(cues(400, true), 800.0).expect("a prediction");
    let tall = worked.iter().filter(|[_, height]| *height > 40.0).count();
    assert!(tall > 20, "only {tall} rows are taller than two lines");
}
