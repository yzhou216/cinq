// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Hooks that the widget of [`wrap`](super::wrap) calls around its content

use iced::{
    Element, Event, Renderer, Theme,
    advanced::{
        Shell,
        layout::Layout,
        mouse,
        widget::{Operation, tree::Tree},
    },
};

use crate::front::Message;

pub trait Intercept {
    /// Handles an event before the content sees it, and returns whether
    /// the content sees it at all
    fn before(
        &self,
        _event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _shell: &mut Shell<'_, Message>,
    ) -> bool {
        true
    }

    /// Returns the events that the content sees in place of the event, or
    /// nothing when it sees the event itself
    fn rewrite(
        &self,
        _content: &mut Element<'_, Message>,
        _tree: &mut Tree,
        _event: &Event,
        _layout: Layout<'_>,
        _renderer: &Renderer,
    ) -> Option<Vec<Event>> {
        None
    }

    fn after(
        &self,
        _content: &mut Element<'_, Message>,
        _tree: &mut Tree,
        _event: &Event,
        _layout: Layout<'_>,
        _renderer: &Renderer,
        _shell: &mut Shell<'_, Message>,
    ) {
    }

    fn under(&self, _layout: Layout<'_>, _renderer: &mut Renderer, _theme: &Theme) {}

    /// Tells an operation about the content, before the content tells it
    /// about itself
    fn operate(&self, _layout: Layout<'_>, _operation: &mut dyn Operation) {}

    /// Returns whether the content takes part: draws, sees events, and
    /// shows its overlays.  Content that does not take part still lays
    /// out, answers operations, and keeps the state that its widgets hold,
    /// but tells them when it begins and ends, so that those that look for
    /// places to act on leave the places in it out.
    fn shown(&self) -> bool {
        true
    }
}
