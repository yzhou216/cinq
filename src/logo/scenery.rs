// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The stage, the curtains, and the valance, which stand behind the digit

use kurbo::{Affine, Ellipse, ParamCurve, PathEl, QuadBez, Shape};

use super::{
    DARK_RED, GOLD, PLUM, RED, TOLERANCE,
    geometry::{arch, curve_to, line_to, move_to, scallop},
    layer::Layer,
};

/// Stage behind the curtains, under the arch of the valance
pub(super) fn stage() -> Layer {
    let stage = top_arch().path_elements(TOLERANCE).chain([
        line_to((116.0, 110.0)),
        line_to((12.0, 110.0)),
        PathEl::ClosePath,
    ]);
    Layer::fill(stage.collect(), PLUM)
}

pub(super) fn beam() -> Layer {
    let beam = [
        move_to((57.0, 28.0)),
        line_to((71.0, 28.0)),
        line_to((92.0, 104.0)),
        line_to((36.0, 104.0)),
        PathEl::ClosePath,
    ];
    Layer::fill(beam.into_iter().collect(), GOLD).opacity(0.14)
}

pub(super) fn pool() -> Layer {
    let pool = Ellipse::new((64.0, 101.0), (26.0, 5.0), 0.0);
    Layer::fill(pool.to_path(TOLERANCE), GOLD).opacity(0.3)
}

/// Left curtain, drawn back by its cord and flaring toward the floor,
/// which the right one mirrors
pub(super) fn curtain() -> Layer {
    let curtain = [
        move_to((14.0, 38.0)),
        line_to((40.0, 38.0)),
        // Inner edge, sweeping in to the cord, then falling to the floor
        curve_to((36.0, 58.0), (28.0, 72.0), (22.0, 82.0)),
        curve_to((26.0, 92.0), (30.0, 102.0), (33.0, 110.0)),
        line_to((5.0, 110.0)),
        // Outer edge
        curve_to((9.0, 86.0), (12.0, 60.0), (14.0, 38.0)),
        PathEl::ClosePath,
    ];
    Layer::fill(curtain.into_iter().collect(), RED)
}

/// Folds of the left curtain, which gather at its cord
pub(super) fn folds() -> Layer {
    let folds = [
        move_to((31.0, 42.0)),
        curve_to((28.0, 58.0), (22.0, 71.0), (16.0, 81.0)),
        move_to((16.0, 85.0)),
        curve_to((19.0, 94.0), (21.0, 102.0), (23.0, 109.0)),
    ];
    Layer::stroke(folds.into_iter().collect(), DARK_RED, 2.5)
}

/// Cord that ties the left curtain back
pub(super) fn cord() -> Layer {
    let cord = QuadBez::new((9.5, 80.0), (16.0, 86.5), (23.0, 82.0));
    Layer::stroke(cord.to_path(TOLERANCE), GOLD, 3.4)
}

/// Valance across the top of the stage: a band that follows the arch, with
/// its lower edge scalloped
pub(super) fn valance() -> Layer {
    let top = top_arch();
    let lower = Affine::translate((0.0, 14.0)) * top;
    // Five scallops, from the right of the lower edge to its left
    let end = |step: u8| lower.eval(f64::from(step) / 5.0);
    let scallops = (0..5)
        .rev()
        .flat_map(|step| scallop(end(step + 1), end(step), 6.0).append_iter(TOLERANCE));
    let valance = top
        .path_elements(TOLERANCE)
        .chain([line_to(lower.p2)])
        .chain(scallops)
        .chain([PathEl::ClosePath]);
    Layer::fill(valance.collect(), GOLD)
}

/// Front of the stage, curving toward the audience
pub(super) fn stage_front() -> Layer {
    let top = arch((3.0, 104.0), 108.0, (125.0, 104.0));
    let bottom = arch((123.0, 114.0), 127.0, (5.0, 114.0));
    let front = top.path_elements(TOLERANCE).chain([
        line_to(bottom.p0),
        PathEl::QuadTo(bottom.p1, bottom.p2),
        PathEl::ClosePath,
    ]);
    Layer::fill(front.collect(), GOLD)
}

/// Arch that the valance and the stage under it follow
fn top_arch() -> QuadBez {
    arch((14.0, 30.0), 12.0, (114.0, 30.0))
}
