// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A screen for the tests, which lays out the cue list as iced would and runs
//! the tasks of the update against it, so that the keys of a page land where
//! a view of the list puts them and the messages that a mouse costs add up

use futures::{FutureExt, StreamExt};
use iced::{
    Point, Rectangle, Size, Task, Vector,
    advanced::widget::{
        Id,
        operation::{Operation, Outcome, Scrollable},
    },
    widget::operation::{AbsoluteOffset, RelativeOffset},
};
use iced_runtime::{Action, task::into_stream};

use super::typing_task;
use crate::front::{App, Message, layout};

/// Height of a row, in pixels
const ROW: f32 = 20.0;

/// Height of the cue list in view, which shows five rows
const VIEW: f32 = 100.0;

/// Polls of a task that give nothing, after which it has nothing more to say
const POLLS_TO_SETTLE: usize = 4;

/// The app and the offset of its cue list, which each message that reaches
/// the app counts, as each one rebuilds the whole window
pub(in crate::front::update) struct Screen {
    pub app: App,
    pub offset: f32,
    pub messages: usize,
}

/// Scroll position of the cue list, which operations move
struct Bar<'a> {
    offset: &'a mut f32,
    most: f32,
}

impl Scrollable for Bar<'_> {
    fn snap_to(&mut self, offset: RelativeOffset<Option<f32>>) {
        if let Some(y) = offset.y {
            *self.offset = y * self.most;
        }
    }

    fn scroll_to(&mut self, offset: AbsoluteOffset<Option<f32>>) {
        if let Some(y) = offset.y {
            *self.offset = y.clamp(0.0, self.most);
        }
    }

    fn scroll_by(&mut self, offset: AbsoluteOffset, _: Rectangle, _: Rectangle) {
        *self.offset = (*self.offset + offset.y).clamp(0.0, self.most);
    }
}

impl Screen {
    pub fn of(app: App) -> Self {
        Self {
            app,
            offset: 0.0,
            messages: 0,
        }
    }

    /// Types `keys`, which the update answers with a task to run
    pub fn typing(mut self, keys: &str) -> Self {
        let (app, task) = typing_task(std::mem::take(&mut self.app), keys);
        self.app = app;
        self.run(task);
        self
    }

    /// Hands `message` to the app, as the runtime does for each message
    pub fn deliver(&mut self, message: Message) {
        self.messages += 1;
        let (app, task) = std::mem::take(&mut self.app).next(message);
        self.app = app;
        self.run(task);
    }

    /// Turns the wheel by `rows`, which scrolls the list at once and tells
    /// the app only while the subscription listens to the wheel
    pub fn wheeled(mut self, rows: f32) -> Self {
        self.offset = (self.offset + rows * ROW).clamp(0.0, self.most());
        if self.app.watching_wheel() {
            self.deliver(Message::Wheeled);
        }
        self
    }

    /// Drags the bar of the list by `rows`, which presses it first and then
    /// moves the list with no message at all
    pub fn dragged(mut self, rows: f32) -> Self {
        self.deliver(Message::Clicked);
        self.offset = (self.offset + rows * ROW).clamp(0.0, self.most());
        self
    }

    /// Measures the rows of the list and hands the app what the measure found
    pub fn measured(mut self) -> Self {
        let task = self.app.measure_rows();
        self.run(task);
        self
    }

    /// Returns the selected row, counted from one
    pub fn row(&self) -> Option<usize> {
        self.app.row().map(|row| row + 1)
    }

    fn most(&self) -> f32 {
        (self.app.row_count() as f32 * ROW - VIEW).max(0.0)
    }

    /// Runs the operations that `task` asks for against the list, and hands
    /// the app what it answers, until it has nothing more to say
    fn run(&mut self, task: Task<Message>) {
        let Some(mut stream) = into_stream(task) else {
            return;
        };
        let mut ended = false;
        let mut quiet = 0;
        while !ended && quiet < POLLS_TO_SETTLE {
            let (mut operations, mut messages) = (Vec::new(), Vec::new());
            while let Some(next) = stream.next().now_or_never() {
                match next {
                    Some(Action::Output(message)) => messages.push(message),
                    Some(Action::Widget(operation)) => operations.push(operation),
                    Some(_) => {}
                    None => {
                        ended = true;
                        break;
                    }
                }
            }
            quiet = if operations.is_empty() && messages.is_empty() {
                quiet + 1
            } else {
                0
            };
            operations
                .into_iter()
                .for_each(|operation| self.operate(operation));
            messages
                .into_iter()
                .for_each(|message| self.deliver(message));
        }
    }

    /// Visits the list with `operation`, link by link of its chain
    fn operate(&mut self, mut operation: Box<dyn Operation>) {
        let content = self.app.row_count() as f32 * ROW;
        let most = self.most();
        loop {
            operation.traverse(&mut |operation| {
                operation.scrollable(
                    Some(&Id::new(layout::CUES)),
                    Rectangle::new(Point::ORIGIN, Size::new(300.0, VIEW)),
                    Rectangle::new(Point::ORIGIN, Size::new(300.0, content)),
                    Vector::new(0.0, self.offset),
                    &mut Bar {
                        offset: &mut self.offset,
                        most,
                    },
                );
            });
            match operation.finish() {
                Outcome::Chain(next) => operation = next,
                _ => break,
            }
        }
    }
}
