// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use iced::{Event, event::Status, mouse, window};

use super::{clicked, in_window, side_pressed};
use crate::{
    back::{Audio, Fault, Lights, Network, Video},
    front::{App, Cinq, Message, update::Keeper},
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
    let heard = |event, window| {
        clicked(event, Status::Ignored, window)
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
        Some(Message::Remeasure)
    ));
    assert!(heard(pressed, stage).is_none());
    assert!(heard(wheeled, stage).is_none());
}

#[test]
fn subscription_asks_for_a_look_while_an_audio_device_has_failed() {
    let (lights, light_reports) = Lights::open();
    let mut cinq = Cinq {
        app: App::default(),
        // No audio host is named cinq, so this device is never there
        audio: Audio::open(Some("cinq:none")),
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
            let _ = cinq.update(Message::NetworkChecked);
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
