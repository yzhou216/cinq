// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    any::Any,
    sync::{Arc, Mutex},
};

use iced::{
    Element, Event, Rectangle, Size, Theme,
    advanced::{
        Shell,
        clipboard::Null,
        layout::{self, Layout},
        renderer,
        widget::{Id, Operation, Tree},
    },
    mouse,
    widget::space,
};

use super::{Intercept, wrap};
use crate::front::{
    Message,
    view::widget::{hint::Hidden, probe::renderer},
};

/// Calls that the intercept and the operations it meets have logged
type Log = Arc<Mutex<Vec<String>>>;

/// Intercept that logs the calls it takes, and that shows its content and
/// lets events through as it is told
struct Probe {
    shown: bool,
    before: bool,
    log: Log,
}

impl Probe {
    fn note(&self, call: &str) {
        self.log
            .lock()
            .expect("the calls can be locked")
            .push(call.to_owned());
    }
}

impl Intercept for Probe {
    fn before(
        &self,
        _event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _shell: &mut Shell<'_, Message>,
    ) -> bool {
        self.note("before");
        self.before
    }

    fn after(
        &self,
        _content: &mut Element<'_, Message>,
        _tree: &mut Tree,
        _event: &Event,
        _layout: Layout<'_>,
        _renderer: &iced::Renderer,
        _shell: &mut Shell<'_, Message>,
    ) {
        self.note("after");
    }

    fn under(&self, _layout: Layout<'_>, _renderer: &mut iced::Renderer, _theme: &Theme) {
        self.note("under");
    }

    fn operate(&self, _layout: Layout<'_>, _operation: &mut dyn Operation) {
        self.note("operate");
    }

    fn shown(&self) -> bool {
        self.shown
    }
}

/// Operation that logs the markers of hidden content that reach it
struct Markers(Log);

impl Operation for Markers {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(Hidden(hidden)) = state.downcast_ref() {
            self.0
                .lock()
                .expect("the calls can be locked")
                .push(format!("hidden {hidden}"));
        }
    }
}

/// Returns the calls that the wrapped space logs as the operation of
/// `shown` or hidden content goes through it
fn operated(shown: bool) -> Vec<String> {
    let log = Log::default();
    let probe = Probe {
        shown,
        before: true,
        log: Arc::clone(&log),
    };
    let mut element = wrap(space(), probe);
    let mut tree = Tree::new(element.as_widget());
    let node = layout::Node::new(Size::ZERO);
    element.as_widget_mut().operate(
        &mut tree,
        Layout::new(&node),
        &renderer(),
        &mut Markers(Arc::clone(&log)),
    );
    log.lock().expect("the calls can be locked").clone()
}

/// Returns the calls that the wrapped space logs as a cursor leaves it, where
/// the intercept lets the event through when `before` says so
fn updated(shown: bool, before: bool) -> Vec<String> {
    let log = Log::default();
    let probe = Probe {
        shown,
        before,
        log: Arc::clone(&log),
    };
    let mut element = wrap(space(), probe);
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
    log.lock().expect("the calls can be locked").clone()
}

/// Returns the calls that the wrapped space logs as it is drawn
fn drawn(shown: bool) -> Vec<String> {
    let log = Log::default();
    let probe = Probe {
        shown,
        before: true,
        log: Arc::clone(&log),
    };
    let element = wrap(space(), probe);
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
    log.lock().expect("the calls can be locked").clone()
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
