// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{choices, chosen, default_label, named};
use crate::{
    back::{Device, ListedDevice},
    front::{App, app::Devices, config::Config},
};

fn device(id: &str, name: &str) -> ListedDevice {
    ListedDevice {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn devices_go_by_name_and_by_id_where_they_share_a_name() {
    let devices = [
        device("alsa:pipewire", "PipeWire Sound Server"),
        device("alsa:hw:CARD=1,DEV=0", "USB Audio"),
        device("alsa:plughw:CARD=1,DEV=0", "USB Audio"),
        device("alsa:house", ""),
    ];
    let labels: Vec<String> = choices(&devices, "System default")
        .into_iter()
        .map(|option| option.label)
        .collect();
    assert_eq!(
        labels,
        [
            "System default",
            "PipeWire Sound Server",
            "USB Audio (alsa:hw:CARD=1,DEV=0)",
            "USB Audio (alsa:plughw:CARD=1,DEV=0)",
            "alsa:house",
        ]
    );
}

#[test]
fn output_chooses_its_device_by_id_or_else_by_its_only_name() {
    let devices = [
        device("wasapi:{one}", "Speakers (VB-Audio Virtual Cable)"),
        device("alsa:hw:CARD=1,DEV=0", "USB Audio"),
        device("alsa:plughw:CARD=1,DEV=0", "USB Audio"),
    ];
    let options = choices(&devices, "Default device");
    let named = |id: &str, name: &str| Device::Named {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let id = |device: &Device| {
        chosen(&options, device).and_then(|option| option.device.id().map(str::to_owned))
    };
    assert_eq!(
        chosen(&options, &Device::Default).map(|option| &option.device),
        Some(&Device::Default)
    );
    assert_eq!(
        id(&named("wasapi:{one}", "Speakers")).as_deref(),
        Some("wasapi:{one}")
    );
    // Show made on another machine, whose ID this one lacks
    assert_eq!(
        id(&named(
            "wasapi:{other}",
            "Speakers (VB-Audio Virtual Cable)"
        ))
        .as_deref(),
        Some("wasapi:{one}")
    );
    // Name of two devices, which no list can tell apart
    assert_eq!(id(&named("alsa:hw:CARD=2,DEV=0", "USB Audio")), None);
    assert_eq!(id(&named("coreaudio:gone", "Gone")), None);
}

#[test]
fn the_default_option_of_an_output_names_the_device_that_the_sidebar_chooses() {
    let app = |chosen: Device| App {
        devices: Devices::default().with_listing(
            0,
            Ok(vec![device("alsa:pipewire", "PipeWire Sound Server")]),
        ),
        config: Config::default().with_audio_device(chosen),
        ..App::default()
    };
    assert_eq!(
        default_label(&app(Device::Default)),
        "Default device (System default)"
    );
    assert_eq!(
        default_label(&app(Device::by_id("alsa:pipewire"))),
        "Default device (PipeWire Sound Server)"
    );
    assert_eq!(
        default_label(&app(Device::by_id("alsa:gone"))),
        "Default device (alsa:gone)",
        "a choice that is not there goes by its ID, as in the sidebar"
    );
}

#[test]
fn a_warning_about_the_default_device_names_the_id_that_the_list_chooses() {
    let app = App {
        config: Config::default().with_audio_device(Device::by_id("alsa:nonexistent-main")),
        ..App::default()
    };
    assert_eq!(
        named(&app, &Device::Default),
        "Default device (alsa:nonexistent-main)"
    );
    let card = Device::Named {
        id: "alsa:front:CARD=PCH,DEV=0".to_owned(),
        name: String::new(),
    };
    assert_eq!(named(&app, &card), "alsa:front:CARD=PCH,DEV=0");
}
