// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The digit 5 and the name on the front of the stage

use kurbo::{Affine, BezPath, Circle, Shape};

use super::{
    CREAM, GAPS, NAME_SCALE, PEN, PLUM, SIZE, TOLERANCE,
    geometry::{around, at, curve_to, line_to, move_to},
    layer::Layer,
};

/// Digit 5, center stage: a top bar, a stem, and a round bowl, drawn as one
/// stroke
pub(super) fn five() -> Layer {
    let bowl = Circle::new((63.5, 76.0), 14.0);
    let five = [
        move_to((76.5, 46.0)),
        line_to((51.5, 46.0)),
        line_to(at(bowl, -160.0)),
    ]
    .into_iter()
    .chain(around(bowl, -160.0, 145.0).append_iter(TOLERANCE));
    Layer::stroke(five.collect(), CREAM, 9.0)
}

/// Name on the front of the stage, lettered in strokes like the 5: c, i,
/// n, and q, each 10 units high and spaced by [`GAPS`], then set at
/// [`NAME_SCALE`] of that size in the middle of the stage
pub(super) fn name() -> [Layer; 2] {
    let half = PEN / 2.0;
    let c = Circle::new((5.0, 5.0), 5.0);
    let i = at(c, 40.0).x + half + GAPS[0] + half;
    let n = i + half + GAPS[1] + half;
    let q = Circle::new((n + 9.0 + half + GAPS[2] + half + 5.0, 5.0), 5.0);
    let tail = q.center.x + 5.0;
    let letters: BezPath = around(c, 40.0, 320.0)
        .path_elements(TOLERANCE)
        .chain([
            move_to((i, 0.0)),
            line_to((i, 10.0)),
            move_to((n, 10.0)),
            line_to((n, 0.0)),
            move_to((n, 4.5)),
            curve_to((n, 1.6), (n + 2.0, 0.0), (n + 4.5, 0.0)),
            curve_to((n + 7.0, 0.0), (n + 9.0, 1.6), (n + 9.0, 4.5)),
            line_to((n + 9.0, 10.0)),
        ])
        .chain(q.path_elements(TOLERANCE))
        .chain([move_to((tail, 0.0)), line_to((tail, 13.0))])
        .collect();
    let dot = Circle::new((i, -4.4), 1.7);
    // Ink runs from half a pen left of the c to half a pen right of the
    // tail of the q, so its middle is halfway to the tail
    let place = Affine::translate((SIZE / 2.0 - NAME_SCALE * tail / 2.0, 114.0))
        * Affine::scale(NAME_SCALE);
    [
        Layer::stroke(place * letters, PLUM, PEN * NAME_SCALE),
        Layer::fill(place * dot.to_path(TOLERANCE), PLUM),
    ]
}
