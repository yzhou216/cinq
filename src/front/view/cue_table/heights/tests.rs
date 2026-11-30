// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::rc::Rc;

use iced::Size;

use super::heights;
use crate::{
    back::{Cue, CueId, Kind, fresh},
    front::{
        App,
        view::{
            cue_table::{Column, cells::Header, fitting::fitting, layout::Layout, table_of},
            widget::probe::Rig,
        },
    },
};

/// Widths of the list, from a narrow window to a wide one, some of whole
/// columns of the font and some not
const ROOMS: [f32; 6] = [420.0, 640.0, 777.3, 1024.0, 1111.1, 2400.0];

/// Random numbers that every run of a test gets the same of
struct Dice(u64);

impl Dice {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % most
    }

    /// Returns a word of up to `longest` characters, some of which are
    /// wide, accented, or break after a hyphen, a dot, or a slash
    fn word(&mut self, longest: usize) -> String {
        const PIECES: [&str; 14] = [
            "a", "W", "i", "m", "0", "-", ".", "/", "_", "e", "\u{e9}", "\u{65e5}", "\u{672c}", "x",
        ];
        (0..=self.below(longest))
            .map(|_| PIECES[self.below(PIECES.len())])
            .collect()
    }

    fn text(&mut self, words: usize, longest: usize) -> String {
        (0..=self.below(words))
            .map(|_| self.word(longest))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Returns a list of `count` cues of every kind, with names and files of
/// every length, in groups that hold groups, some of them collapsed
pub(in crate::front::view::cue_table) fn cues(count: u32, groups: bool) -> Vec<Cue> {
    let mut dice = Dice(7);
    let mut depth = 0_u8;
    (1..=count)
        .map(|id| {
            let kind = match dice.below(9) {
                0 if groups => Kind::Group,
                1 => Kind::Light,
                2 => Kind::Network,
                3 => Kind::Memo,
                4 if id > 1 => Kind::Start,
                5 => Kind::Picture,
                _ => Kind::Audio,
            };
            // A group opens a level, and a few cues later the level closes
            let at = depth;
            depth = match (kind, dice.below(6)) {
                (Kind::Group, _) if depth < 2 => depth + 1,
                (_, 0) => depth.saturating_sub(1),
                _ => depth,
            };
            let name = match dice.below(5) {
                0 => dice.word(120),
                1 => "Cue".to_owned(),
                _ => dice.text(14, 12),
            };
            let file = matches!(kind, Kind::Audio | Kind::Picture)
                .then(|| format!("{}.wav", dice.word(70)));
            let message = (kind == Kind::Network).then(|| dice.text(12, 9));
            let target =
                (kind == Kind::Start).then(|| CueId(1 + dice.below(id as usize - 1) as u32));
            let collapsed = kind == Kind::Group && dice.below(3) == 0;
            Cue::new(CueId(id), dice.word(6), kind, name)
                .depth(at)
                .maybe_file(file)
                .maybe_message(message)
                .maybe_target(target)
                .collapsed(collapsed)
                .build()
        })
        .collect()
}

/// Top and height of each row
type Spans = Vec<[f32; 2]>;

/// Spans of the rows as they are worked out and as iced lays them out, and
/// the height of the table in both
type Compared = (Spans, Spans, [f32; 2]);

/// Returns, for each row of the list of `cues` in a room `room` wide, its top
/// and height as they are worked out and as iced lays them out, and the
/// height of the table in both, or none where the prediction gives way
fn compared(cues: Vec<Cue>, room: f32) -> Option<Compared> {
    let app = App {
        workspace: fresh(cues),
        ..App::default()
    };
    let layout = Rc::new(Layout::of(&app.workspace, app.current()));
    let columns = fitting(&app, &layout, room);
    let counting = columns.iter().all(|&(column, _)| column != Column::Target);
    let worked = heights(&app, &layout, &columns, room, counting)?;
    let table = table_of(
        &app,
        &layout,
        &columns,
        counting,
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
