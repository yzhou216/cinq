// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::any::Any;

use iced::{
    Rectangle,
    advanced::widget::{Id, Operation},
};

use super::{app, rig};
use crate::front::{layout::Tops, view::widget::probe::Rig};

/// What an operation is told of where the rows of the list start
#[derive(Default)]
struct Told(Option<Tops>);

impl Operation for Told {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(tops) = state.downcast_ref::<Tops>() {
            self.0 = Some(tops.clone());
        }
    }
}

/// Returns the top of every row, as the list in `rig` tells it
fn told(rig: &mut Rig<'_>) -> Vec<f32> {
    let mut told = Told::default();
    rig.operate(&mut told);
    let tops = told.0.expect("the list tells where its rows start");
    (0..).map_while(|row| tops.top(row)).collect()
}

#[test]
fn a_list_that_builds_the_rows_near_the_window_tells_the_tops_of_all_its_rows() {
    let app = app(500, 1);
    let near = told(&mut rig(&app, 200));
    let whole = told(&mut rig(&app, usize::MAX));
    // Groups of the cues leave fewer rows than cues, still more than the window builds
    assert_eq!(near.len(), whole.len());
    assert!(near.len() > 200, "the list has {} rows", near.len());
    near.iter()
        .zip(&whole)
        .enumerate()
        .for_each(|(row, (a, b))| {
            assert!((a - b).abs() < 0.01, "row {row} starts at {a} and at {b}");
        });
}
