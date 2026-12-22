// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use crate::{
    back::{Device, ListedDevice},
    front::{
        App,
        app::Devices,
        config::{Config, Source},
    },
};

fn device(id: &str) -> ListedDevice {
    ListedDevice {
        id: id.to_owned(),
        name: id.to_owned(),
    }
}

fn listed(id: &str) -> Result<Vec<ListedDevice>, String> {
    Ok(vec![device(id)])
}

#[test]
fn listing_that_ends_after_a_newer_one_does_not_replace_it() {
    let (app, first) = App::default().list_devices();
    let (app, second) = app.list_devices();
    assert_eq!((first.units(), second.units()), (1, 1));
    let newer = app.with_audio_devices(2, listed("new"));
    let after = newer.with_audio_devices(1, listed("old"));
    assert_eq!(after.devices.listed(), [device("new")]);
}

#[test]
fn listing_that_ends_before_a_newer_one_is_ignored() {
    let (app, _) = App::default().list_devices();
    let (app, _) = app.list_devices();
    let early = app.with_audio_devices(1, listed("old"));
    assert!(early.devices.listed().is_empty());
}

#[test]
fn first_listing_of_a_start_applies() {
    let app = App::default().with_audio_devices(0, listed("first"));
    assert_eq!(app.devices.listed(), [device("first")]);
}

fn failing() -> App {
    let app = App::default();
    App {
        problems: app.problems.with_device(Some("gone".to_owned())),
        ..app
    }
}

#[test]
fn choosing_a_device_without_a_configuration_directory_lasts_until_cinq_ends() {
    let (app, task) = failing().chose_audio_device(Device::by_id("usb"));
    assert_eq!(app.config.sound.device.id(), Some("usb"));
    assert_eq!(app.problems.device, None);
    assert_eq!(task.units(), 0);
}

#[test]
fn choosing_a_device_keeps_the_choice_in_the_configuration_file() {
    let mut config = Config::default();
    config.source = Source::Missing(PathBuf::from("cinq/config.toml"));
    let app = App {
        config,
        ..failing()
    };
    let (chosen, task) = app.chose_audio_device(Device::by_id("usb"));
    assert_eq!(chosen.config.sound.device.id(), Some("usb"));
    assert_eq!(task.units(), 1);
    let (default, _) = chosen.chose_audio_device(Device::Default);
    assert_eq!(default.config.sound.device, Device::Default);
}

#[test]
fn choices_of_a_device_are_numbered_in_the_order_they_are_made() {
    let (devices, first) = Devices::default().chose();
    let (_, second) = devices.chose();
    assert!(first < second);
}
