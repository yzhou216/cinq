// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Column of entries as tall as each other, of which only those near the
//! window are built
//!
//! The column is as tall as all its entries, and each lies where it would in
//! a column of them all, but the widget builds only the entries that lie in
//! view and a window of the same height above and below, under a spacer as
//! tall as the entries left out above them.  The entries are as tall as the
//! first, which the widget measures at every layout, and it builds them all
//! if one is not.  Where the entries lie is a matter of the scroll offset,
//! which a widget sees only as the part of itself that is in view when it
//! handles an event, so the widget keeps the range that it wants in its state
//! and asks for the layout again as soon as an entry in view lies outside
//! the range built, which iced does before it draws the next frame.

use std::ops::Range;

use iced::{
    Element, Renderer,
    advanced::{
        layout::{self, Layout},
        widget::tree::Tree,
    },
    widget::{column, space},
};

use crate::front::Message;

#[cfg(test)]
mod tests;
mod widget;

/// Entries that the first layout builds, before the widget has seen how many
/// are in view
const FIRST: usize = 24;

/// Makes the entries in a range
type Build<'a> = Box<dyn Fn(Range<usize>) -> Vec<Element<'a, Message>> + 'a>;

/// Returns the `count` entries that `build` makes for a range of them, with
/// `spacing` between them
pub fn entries<'a>(
    count: usize,
    spacing: f32,
    build: impl Fn(Range<usize>) -> Vec<Element<'a, Message>> + 'a,
) -> Element<'a, Message> {
    Element::new(Entries {
        count,
        spacing,
        build: Box::new(build),
        content: space().into(),
        tops: Vec::new(),
        built: 0..0,
    })
}

struct Entries<'a> {
    count: usize,
    spacing: f32,
    build: Build<'a>,
    /// Column of the entries that the widget has built
    content: Element<'a, Message>,
    /// Distance from the top of the column to the top of each entry, summed
    /// as a column sums them, to the last bit
    tops: Vec<f32>,
    built: Range<usize>,
}

/// What the widget keeps between views
#[derive(Default)]
struct State {
    /// Entries that the next layout builds, once an event has shown which
    /// entries are in view
    want: Option<Range<usize>>,
    /// Whether an entry was taller than the first, so that all are built
    whole: bool,
}

/// Returns the top of each of `count` entries `height` tall
fn stacked(count: usize, height: f32, spacing: f32) -> Vec<f32> {
    std::iter::successors(Some(0.0_f32), |&top| Some((top + height) + spacing))
        .take(count)
        .collect()
}

/// Returns the height of a spacer that puts the entry after it, and the
/// spacing between them, at `top` to the last bit
fn spacer(top: f32, spacing: f32) -> f32 {
    let guess = top - spacing;
    let near = |steps: i32| f32::from_bits(guess.to_bits().wrapping_add_signed(steps));
    (0..=4)
        .flat_map(|step| [near(step), near(-step)])
        .find(|&height| height + spacing == top)
        .unwrap_or(guess)
}

impl<'a> Entries<'a> {
    /// Returns the height of the first entry, as the text engine sets it
    fn measure(&self, renderer: &Renderer, limits: &layout::Limits) -> f32 {
        let mut first: Element<'a, Message> = column((self.build)(0..1)).into();
        let mut tree = Tree::empty();
        tree.diff_children(std::slice::from_ref(&first));
        first
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
            .size()
            .height
    }

    /// Builds the entries in `range` under a spacer and lays them out,
    /// telling whether each is as tall as `height`
    fn arrange(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
        range: Range<usize>,
        height: f32,
    ) -> (layout::Node, bool) {
        let above = (range.start > 0).then(|| spacer(self.tops[range.start], self.spacing));
        let spaced: Vec<Element<'a, Message>> = above
            .map(|above| space().height(above).into())
            .into_iter()
            .chain((self.build)(range.clone()))
            .collect();
        self.built = range;
        self.content = column(spaced).spacing(self.spacing).into();
        tree.diff_children(std::slice::from_ref(&self.content));
        let node = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let uniform = node
            .children()
            .iter()
            .skip(usize::from(above.is_some()))
            .all(|entry| entry.size().height.to_bits() == height.to_bits());
        (node, uniform)
    }

    /// Returns the entries that lie in part between `from` and `to`, counted
    /// in pixels from the top of the column
    fn within(&self, from: f32, to: f32) -> Range<usize> {
        let first = self
            .tops
            .partition_point(|&top| top <= from)
            .saturating_sub(1);
        let end = self.tops.partition_point(|&top| top < to);
        first.min(end)..end
    }

    /// Returns where the column of the built entries lies
    fn column(layout: Layout<'_>) -> Layout<'_> {
        layout
            .children()
            .next()
            .expect("the layout holds the column of the built entries")
    }
}
