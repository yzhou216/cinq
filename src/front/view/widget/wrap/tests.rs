// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod logging;

use std::sync::Arc;

use iced::{
    Event, Rectangle, Size, Theme,
    advanced::{
        Shell,
        clipboard::Null,
        layout::{self, Layout},
        renderer,
        widget::Tree,
    },
    mouse,
};

use self::logging::{Markers, Probe, calls};
use crate::front::view::widget::probe::renderer;

/// Returns the calls that the wrapped space logs as the operation of
/// `shown` or hidden content goes through it
fn operated(shown: bool) -> Vec<String> {
    let (mut element, log) = Probe::around(shown, true);
    let mut tree = Tree::new(element.as_widget());
    let node = layout::Node::new(Size::ZERO);
    element.as_widget_mut().operate(
        &mut tree,
        Layout::new(&node),
        &renderer(),
        &mut Markers(Arc::clone(&log)),
    );
    calls(&log)
}

/// Returns the calls that the wrapped space logs as a cursor leaves it, where
/// the intercept lets the event through when `before` says so
fn updated(shown: bool, before: bool) -> Vec<String> {
    let (mut element, log) = Probe::around(shown, before);
    let mut tree = Tree::new(element.as_widget());
    let node = layout::Node::new(Size::ZERO);
    let mut messages = Vec::new();
    element.as_widget_mut().update(
        &mut tree,
        &Event::Mouse(mouse::Event::CursorLeft),
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &renderer(),
        &mut Null,
        &mut Shell::new(&mut messages),
        &Rectangle::default(),
    );
    calls(&log)
}

fn drawn(shown: bool) -> Vec<String> {
    let (element, log) = Probe::around(shown, true);
    let tree = Tree::new(element.as_widget());
    let node = layout::Node::new(Size::ZERO);
    element.as_widget().draw(
        &tree,
        &mut renderer(),
        &Theme::Dark,
        &renderer::Style {
            text_color: iced::Color::BLACK,
        },
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &Rectangle::default(),
    );
    calls(&log)
}

#[test]
fn shown_content_takes_operations_without_markers() {
    assert_eq!(operated(true), ["operate"]);
}

#[test]
fn hidden_content_brackets_its_operations_with_markers_after_the_intercept() {
    assert_eq!(operated(false), ["operate", "hidden true", "hidden false"]);
}

#[test]
fn shown_content_sees_events_that_the_intercept_lets_through_before_and_after() {
    assert_eq!(updated(true, true), ["before", "after"]);
}

#[test]
fn an_event_that_the_intercept_keeps_from_its_content_is_not_followed_by_after() {
    assert_eq!(updated(true, false), ["before"]);
}

#[test]
fn hidden_content_sees_no_event_and_the_intercept_is_not_asked() {
    assert_eq!(updated(false, true), Vec::<&str>::new());
}

#[test]
fn shown_content_draws_over_the_intercept_underneath() {
    assert_eq!(drawn(true), ["under"]);
}

#[test]
fn hidden_content_draws_nothing_and_the_intercept_is_not_asked() {
    assert_eq!(drawn(false), Vec::<&str>::new());
}

#[test]
fn overlay_of_content_without_one_is_none_shown_or_hidden() {
    let viewport = Rectangle::default();
    [true, false].into_iter().for_each(|shown| {
        let (mut element, _log) = Probe::around(shown, true);
        let mut tree = Tree::new(element.as_widget());
        let node = layout::Node::new(Size::ZERO);
        let overlay = element.as_widget_mut().overlay(
            &mut tree,
            Layout::new(&node),
            &renderer(),
            &viewport,
            iced::Vector::ZERO,
        );
        assert!(overlay.is_none());
    });
}
