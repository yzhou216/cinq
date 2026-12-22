// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod problems;
mod running;
mod truth;

use super::{
    LEAST, SIDEBAR,
    devices::{missing, placeholder},
    label, width,
};
use crate::{
    back::{Device, Fault, OutputId},
    front::{App, Problems, config::Config},
};

#[test]
fn a_long_list_name_gives_way_to_the_count_of_its_cues() {
    assert_eq!(label("Main", 12, 20), "Main (12)");
    assert_eq!(label("Act one, scene two", 7, 12), "Act one\u{2026} (7)");
    assert!(label(&"x".repeat(60), 120, 16).ends_with(" (120)"));
}

#[test]
fn the_sidebar_takes_a_quarter_of_the_window_between_its_least_and_its_most() {
    assert_eq!(width(512.0), LEAST);
    assert_eq!(width(1024.0), 256.0);
    assert_eq!(width(4000.0), SIDEBAR);
}

#[test]
fn the_default_device_list_is_lost_while_an_output_on_the_default_fails() {
    let app = App::default();
    assert!(!missing(&app));
    let failed = App {
        problems: Problems {
            audio: vec![(OutputId(1), Fault::Missing("gone".to_owned()))],
            ..Problems::default()
        },
        ..App::default()
    };
    assert!(missing(&failed), "Main is on the default device");
}

#[test]
fn a_device_that_is_not_found_reads_so_in_words_before_its_id() {
    assert_eq!(placeholder("alsa:front", true), "Not found: alsa:front");
    assert_eq!(placeholder("alsa:front", false), "alsa:front");
}

#[test]
fn the_default_device_list_says_not_found_only_of_a_device_that_is_not_there() {
    let failing = |fault| App {
        config: Config::default().with_audio_device(Device::by_id("alsa:usb")),
        problems: Problems {
            audio: vec![(OutputId(1), fault)],
            ..Problems::default()
        },
        ..App::default()
    };
    // The device is there, and its list was made before it came
    assert!(!missing(&failing(Fault::Refused(
        "the device is busy".to_owned()
    ))));
    assert!(!missing(&failing(Fault::Channels(2))));
    assert!(missing(&failing(Fault::Missing("gone".to_owned()))));
}
