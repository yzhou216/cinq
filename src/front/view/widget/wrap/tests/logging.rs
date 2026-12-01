// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    any::Any,
    sync::{Arc, Mutex},
};

use iced::{
    Element, Event, Rectangle, Theme,
    advanced::{
        Shell,
        layout::Layout,
        widget::{Id, Operation, Tree},
    },
    mouse,
    widget::space,
};

use crate::front::{
    Message,
    view::widget::{
        hint::Hidden,
        wrap::{Intercept, wrap},
    },
};

/// Calls that the intercept and the operations it meets have logged
pub(super) type Log = Arc<Mutex<Vec<String>>>;

/// Intercept that logs the calls it takes, and that shows its content and
/// lets events through as it is told
pub(super) struct Probe {
    shown: bool,
    before: bool,
    log: Log,
}

impl Probe {
    fn note(&self, call: &str) {
        note(&self.log, call.to_owned());
    }

    pub(super) fn around(shown: bool, before: bool) -> (Element<'static, Message>, Log) {
        let log = Log::default();
        let probe = Self {
            shown,
            before,
            log: Arc::clone(&log),
        };
        (wrap(space(), probe), log)
    }
}

fn note(log: &Log, call: String) {
    log.lock().expect("the calls can be locked").push(call);
}

pub(super) fn calls(log: &Log) -> Vec<String> {
    log.lock().expect("the calls can be locked").clone()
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
pub(super) struct Markers(pub(super) Log);

impl Operation for Markers {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(Hidden(hidden)) = state.downcast_ref() {
            note(&self.0, format!("hidden {hidden}"));
        }
    }
}
