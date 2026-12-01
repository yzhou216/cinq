// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Listeners for events of the mouse and the windows

use iced::{Event, Subscription, event, mouse, window};

use crate::front::{Message, Report};

/// Reports a press of any mouse button, captured by a widget or not, so
/// that a click drops a command typed halfway, and tells that the list may
/// scroll with the bar that it presses
pub(super) fn clicked(
    event: Event,
    _status: event::Status,
    window: window::Id,
) -> Option<(window::Id, Message)> {
    matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_)))
        .then_some((window, Message::Clicked))
}

/// Reports a turn of the wheel, after which the cue list may have scrolled and
/// the labels of hint mode no longer lie on their places
pub(super) fn wheeled(
    event: Event,
    _status: event::Status,
    window: window::Id,
) -> Option<(window::Id, Message)> {
    matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }))
        .then_some((window, Message::Wheeled))
}

/// Returns what `listen` reports for the main window only
pub(super) fn in_main(
    main: Option<window::Id>,
    listen: fn(Event, event::Status, window::Id) -> Option<(window::Id, Message)>,
) -> Subscription<Message> {
    event::listen_with(listen)
        .with(main)
        .filter_map(|(main, (window, message))| in_window(main, window, message))
}

/// Keeps `message` only for an event in the main window, since a click or a
/// turn of the wheel in the stage window touches neither the search line, nor
/// hint mode, nor the rows
pub(super) fn in_window(
    main: Option<window::Id>,
    window: window::Id,
    message: Message,
) -> Option<Message> {
    (main == Some(window)).then_some(message)
}

// iced 0.14 never delivers `Drawn` from here, since its `listen_with` drops
// RedrawRequested, so the first page key measures the rows itself
pub(super) fn drawn(event: Event, _status: event::Status, window: window::Id) -> Option<Message> {
    matches!(event, Event::Window(window::Event::RedrawRequested(_)))
        .then_some(Message::Report(Report::Drawn(window)))
}

pub(super) fn focused(event: Event, _status: event::Status, id: window::Id) -> Option<Message> {
    matches!(event, Event::Window(window::Event::Focused))
        .then_some(Message::Report(Report::WindowFocused(id)))
}

pub(super) fn side_pressed(
    event: Event,
    _status: event::Status,
    window: window::Id,
) -> Option<Message> {
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(
            button @ (mouse::Button::Back | mouse::Button::Forward),
        )) => Some(Message::SidePressed(window, button)),
        _ => None,
    }
}
