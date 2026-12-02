// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{
    Element, Point, Rectangle, Size,
    advanced::widget::{Tree, tree},
    widget::{image, space},
};

use super::{Layer, fitted, pictures, rgba, uncovered};
use crate::{back::CueId, front::Message};

#[test]
fn wide_picture_spans_the_width_in_the_middle_of_the_height() {
    let bounds = Rectangle::new(Point::new(10.0, 20.0), Size::new(960.0, 720.0));
    let expected = Rectangle::new(Point::new(10.0, 110.0), Size::new(960.0, 540.0));
    assert_eq!(fitted(bounds, Size::new(1920, 1080)), expected);
}

#[test]
fn tall_picture_spans_the_height_in_the_middle_of_the_width() {
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(1000.0, 500.0));
    let expected = Rectangle::new(Point::new(375.0, 0.0), Size::new(250.0, 500.0));
    assert_eq!(fitted(bounds, Size::new(500, 1000)), expected);
}

#[test]
fn picture_gives_its_size_and_pixels() {
    let pixels = vec![7; 4 * 3 * 2];
    let picture = image::Handle::from_rgba(3, 2, pixels.clone());
    assert_eq!(rgba(&picture), Some((Size::new(3, 2), pixels.as_slice())));
}

#[test]
fn picture_whose_pixels_fall_short_or_that_is_empty_draws_nothing() {
    let short = image::Handle::from_rgba(3, 2, vec![7; 4 * 3]);
    let empty = image::Handle::from_rgba(0, 2, Vec::new());
    assert_eq!(rgba(&short), None);
    assert_eq!(rgba(&empty), None);
}

#[test]
fn pictures_drawn_where_a_stateless_widget_was_have_the_state_that_the_shader_reads() {
    let space: Element<'_, Message> = space().into();
    let mut tree = Tree::new(space.as_widget());
    tree.diff(pictures(Vec::new()).as_widget());
    assert!(matches!(tree.state, tree::State::Some(_)));
}

fn layer(cue: u32, (width, height): (u32, u32), opacity: f32) -> Layer {
    Layer {
        cue: CueId(cue),
        picture: image::Handle::from_rgba(width, height, vec![0; 4 * (width * height) as usize]),
        opacity,
    }
}

/// Returns the cues of the layers that show in a region of 1600 by 900,
/// from the bottom up
fn showing(layers: &[Layer]) -> Vec<u32> {
    let bounds = Rectangle::with_size(Size::new(1600.0, 900.0));
    uncovered(bounds, layers)
        .iter()
        .map(|layer| layer.cue.0)
        .collect()
}

#[test]
fn only_an_opaque_picture_that_covers_the_region_hides_those_below_it() {
    let above = |top: Layer| showing(&[layer(1, (16, 9), 1.0), top]);
    assert_eq!(above(layer(2, (1920, 1080), 1.0)), [2]);
    // Bars leave the region below in view, as a fade does
    assert_eq!(above(layer(2, (4, 3), 1.0)), [1, 2]);
    assert_eq!(above(layer(2, (16, 9), 0.5)), [1, 2]);
}

#[test]
fn picture_short_of_the_region_by_under_a_pixel_covers_it() {
    let bounds = Rectangle::with_size(Size::new(1366.0, 768.0));
    let layers = [layer(1, (16, 9), 1.0), layer(2, (1920, 1080), 1.0)];
    assert_eq!(uncovered(bounds, &layers).len(), 1);
}

fn region(width: f32, height: f32) -> Rectangle {
    Rectangle::with_size(Size::new(width, height))
}

#[test]
fn picture_in_a_region_of_any_size_fits_inside_it_in_finite_numbers() {
    [
        (0.0, 0.0),
        (0.0, 900.0),
        (1600.0, 0.0),
        (1.0, 1.0),
        (7680.0, 4320.0),
        (1.0e7, 3.0),
    ]
    .into_iter()
    .for_each(|(width, height)| {
        [(1, 1), (16, 9), (1, 9000), (9000, 1), (u32::MAX, 1)]
            .into_iter()
            .for_each(|(across, down)| {
                let bounds = region(width, height);
                let fit = fitted(bounds, Size::new(across, down));
                let numbers = [fit.x, fit.y, fit.width, fit.height];
                assert!(numbers.iter().all(|number| number.is_finite()), "{fit:?}");
                assert!(fit.width <= width + 0.01 && fit.height <= height + 0.01);
            });
    });
}

#[test]
fn layers_that_cannot_draw_neither_cover_the_region_nor_go_unlisted() {
    let short = Layer {
        picture: image::Handle::from_rgba(1600, 900, vec![0; 4]),
        ..layer(2, (1600, 900), 1.0)
    };
    assert_eq!(showing(&[layer(1, (16, 9), 1.0), short]), [1, 2]);
    assert_eq!(showing(&[]), Vec::<u32>::new());
}

#[test]
fn only_the_topmost_layer_that_covers_the_region_decides_what_shows() {
    let layers = [
        layer(1, (16, 9), 1.0),
        layer(2, (16, 9), 1.0),
        layer(3, (4, 3), 1.0),
        layer(4, (16, 9), 1.0),
        layer(5, (16, 9), 0.5),
        layer(6, (16, 9), 0.0),
    ];
    assert_eq!(showing(&layers), [4, 5, 6]);
}

#[test]
fn layer_whose_opacity_is_not_a_number_does_not_cover_the_region() {
    let layers = [layer(1, (16, 9), 1.0), layer(2, (16, 9), f32::NAN)];
    assert_eq!(showing(&layers), [1, 2]);
}

#[test]
fn region_without_size_is_covered_by_the_topmost_whole_layer() {
    let layers = [layer(1, (16, 9), 1.0), layer(2, (4, 3), 1.0)];
    assert_eq!(uncovered(region(0.0, 0.0), &layers).len(), 1);
}
