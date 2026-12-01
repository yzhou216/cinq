// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Logo of cinq, French for five: a 5 center stage under a spotlight,
//! between curtains, with the name on the front of the stage
//!
//! The logo is declared here shape by shape, from the back of the stage to
//! the front, on a square grid [`SIZE`] units across whose y axis points
//! down, as that of SVG does.  Angles are in degrees, clockwise from the
//! right.  The program itself leaves this module out: only the build script
//! and the tests compile it.

mod geometry;
mod layer;
mod lettering;
mod scenery;
#[cfg(test)]
mod tests;

use layer::Layer;
use lettering::{five, name};
use scenery::{beam, cord, curtain, folds, pool, stage, stage_front, valance};

const SIZE: f64 = 128.0;

/// Farthest that the Bézier curves standing for arcs and ellipses stray
/// from them, far finer than the logo is ever drawn
const TOLERANCE: f64 = 0.01;

/// Stage, and the name
const PLUM: &str = "#221c2b";
/// Curtains
const RED: &str = "#b3202e";
/// Folds of the curtains
const DARK_RED: &str = "#8e1622";
/// Valance, cords, front of the stage, and light
const GOLD: &str = "#e2b33c";
/// Digit 5
const CREAM: &str = "#f4e6c8";

/// Width of the strokes of the name, at the size that it is lettered at
const PEN: f64 = 3.0;

/// Gaps between the ink of neighbouring letters of the name: c to i, i to
/// n, and n to q.  They differ so that the letters look evenly spaced: the
/// open side of the c adds space of its own, two straight stems need the
/// most, and a round bowl needs less.
const GAPS: [f64; 3] = [2.8, 4.0, 3.4];

/// Size that the name is set at, of the size that it is lettered at
const NAME_SCALE: f64 = 0.8;

pub fn svg() -> String {
    let left = [curtain(), folds(), cord()];
    let right = left.clone().map(Layer::mirrored);
    let layers: String = [stage(), beam(), pool(), five()]
        .into_iter()
        .chain(left)
        .chain(right)
        .chain([valance(), stage_front()])
        .chain(name())
        .map(|layer| layer.to_string())
        .collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {SIZE} {SIZE}\">\n{layers}</svg>\n"
    )
}
