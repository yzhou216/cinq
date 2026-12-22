// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod ticking;
mod watches;

use std::time::Duration;

use iced::{Event, event::Status, mouse, window};

use super::{clicked, events::in_window, side_pressed, wheeled};
use crate::{
    back::{Audio, CueId, Device, Fault, Lights, Network, Video},
    front::{
        App, Cinq, Message, Report,
        update::{
            Keeper,
            tests::{screen::Screen, show},
        },
    },
    waiting,
};

#[test]
fn only_the_back_and_forward_buttons_of_the_mouse_go_along() {
    let window = window::Id::unique();
    let pressed = |button| {
        side_pressed(
            Event::Mouse(mouse::Event::ButtonPressed(button)),
            Status::Ignored,
            window,
        )
    };
    assert!(matches!(
        pressed(mouse::Button::Back),
        Some(Message::SidePressed(id, mouse::Button::Back)) if id == window
    ));
    assert!(matches!(
        pressed(mouse::Button::Forward),
        Some(Message::SidePressed(id, mouse::Button::Forward)) if id == window
    ));
    assert!(pressed(mouse::Button::Left).is_none());
    let released = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Back));
    assert!(side_pressed(released, Status::Ignored, window).is_none());
}

#[test]
fn clicks_and_wheel_turns_in_the_stage_window_are_left_out() {
    let (main, stage) = (window::Id::unique(), window::Id::unique());
    let heard = |event: Event, window| {
        clicked(event.clone(), Status::Ignored, window)
            .or_else(|| wheeled(event, Status::Ignored, window))
            .and_then(|(window, message)| in_window(Some(main), window, message))
    };
    let pressed = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let wheeled = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
    });
    assert!(matches!(
        heard(pressed.clone(), main),
        Some(Message::Clicked)
    ));
    assert!(matches!(
        heard(wheeled.clone(), main),
        Some(Message::Wheeled)
    ));
    assert!(heard(pressed, stage).is_none());
    assert!(heard(wheeled, stage).is_none());
}

#[test]
fn the_end_of_a_press_tells_nothing() {
    let window = window::Id::unique();
    let released = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    assert!(clicked(released.clone(), Status::Ignored, window).is_none());
    assert!(wheeled(released, Status::Ignored, window).is_none());
}

#[test]
fn a_click_costs_one_message_and_a_run_of_wheel_turns_one_in_all() {
    let settled = || {
        let screen = Screen::of(show(Some(CueId(1)))).measured();
        Screen {
            messages: 0,
            ..screen
        }
    };
    // Press tells, and its release does not
    let mut clicked_on = settled();
    clicked_on.deliver(Message::Clicked);
    assert_eq!(clicked_on.messages, 1);
    // Before, each notch cost the message of the turn and the answer of the
    // measure that it asked for
    assert_eq!(settled().wheeled(1.0).messages, 1);
    let turned = (0..20).fold(settled(), |screen, _| screen.wheeled(1.0));
    assert_eq!(turned.messages, 1);
}

#[test]
fn the_wheel_is_listened_to_while_a_measure_holds_or_hint_mode_shows_labels() {
    let listening = |app: &App| app.subscription().units();
    let kept = || Screen::of(show(Some(CueId(1)))).measured().app;
    let moved = kept().scrolled_away();
    assert_eq!(listening(&moved) + 1, listening(&kept()));
    // Labels of hint mode lie on places that the wheel moves them off
    let (labelled, _) = moved.hinting();
    assert_eq!(listening(&labelled), listening(&kept()));
}

#[test]
fn subscription_asks_for_a_look_while_an_audio_device_has_failed() {
    let (lights, light_reports) = Lights::open();
    let mut cinq = Cinq {
        app: App::default(),
        // No audio host is named cinq, so this device is never there
        audio: Audio::open(&Device::by_id("cinq:none")),
        video: Video::default(),
        lights,
        light_reports,
        network: Network::open(),
        keeper: Keeper::new(None),
    };
    let idle = cinq.subscription().units();
    waiting::until("the device answering", || {
        if matches!(
            cinq.app.problems.audio.first(),
            Some((_, Fault::Missing(_)))
        ) {
            Some(())
        } else {
            let _ = cinq.update(Message::Report(Report::NetworkChecked));
            None
        }
    });
    assert_eq!(
        cinq.subscription().units(),
        idle + 1,
        "a timer, while the device is tried again"
    );
}

#[test]
fn picture_due_at_an_odd_time_waits_the_soonest() {
    use super::{SOONEST, until};

    [
        -1.0,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::INFINITY,
        f64::MAX,
        0.0,
    ]
    .into_iter()
    .for_each(|due| assert_eq!(until(due), SOONEST, "due in {due}"));
    assert_eq!(until(0.5), Duration::from_millis(500));
}
