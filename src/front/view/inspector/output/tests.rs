// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::device;
use crate::{
    back::{Command, Device, Fault, ListedDevice, OutputEdit, OutputId},
    front::{
        App, Message, Problems,
        app::Devices,
        config::Config,
        fixtures::{main_of, two_outputs},
        view::devices::choices,
    },
};

/// Returns the interface of `two_outputs`, whose Main cannot play for `fault`
fn failing(fault: Fault) -> App {
    App {
        problems: Problems {
            audio: vec![(OutputId(1), fault)],
            ..Problems::default()
        },
        ..two_outputs()
    }
}

#[test]
fn a_device_that_is_not_there_gets_help_and_one_that_is_gets_none() {
    let missing = failing(Fault::Missing("not found".to_owned()));
    assert_eq!(
        device::hint(&missing, &main_of(&missing)),
        "Connect it, or choose another Default device in the sidebar"
    );
    let channels = failing(Fault::Channels(2));
    assert_eq!(device::hint(&channels, &main_of(&channels)), "");
    assert_eq!(device::hint(&two_outputs(), &main_of(&two_outputs())), "");
}

#[test]
fn a_missing_default_device_keeps_its_name_and_points_to_the_sidebar() {
    let missing = |device: &str| App {
        devices: Devices::default().with_listing(
            0,
            Ok(vec![ListedDevice {
                id: "alsa:pipewire".to_owned(),
                name: "PipeWire Sound Server".to_owned(),
            }]),
        ),
        config: Config::default().with_audio_device(Device::by_id(device)),
        ..failing(Fault::Missing("not found".to_owned()))
    };
    let gone = missing("alsa:gone");
    assert_eq!(
        device::placeholder(&gone, &main_of(&gone)),
        "Not found: Default device (alsa:gone)"
    );
    // Device that is there needs neither, and a named device keeps its own
    let there = App {
        problems: Problems::default(),
        ..missing("alsa:pipewire")
    };
    assert_eq!(
        device::placeholder(&there, &main_of(&there)),
        "Default device (PipeWire Sound Server)"
    );
    let named = App {
        workspace: gone.workspace.clone().apply(Command::EditOutput(
            OutputId(1),
            OutputEdit::Device(Device::Named {
                id: "alsa:usb".to_owned(),
                name: "USB Audio".to_owned(),
            }),
        )),
        ..gone
    };
    assert_eq!(
        device::placeholder(&named, &main_of(&named)),
        "Not found: USB Audio"
    );
    assert_eq!(
        device::hint(&named, &main_of(&named)),
        "Connect the device, or choose another"
    );
}

#[test]
fn choosing_a_device_puts_the_output_on_it_and_the_default_takes_it_off_one() {
    let options = choices(
        &[ListedDevice {
            id: "alsa:usb".to_owned(),
            name: "USB Audio".to_owned(),
        }],
        "Default",
    );
    let [default, usb] = options.as_slice() else {
        panic!("the default and one device");
    };
    assert!(matches!(
        device::picked(OutputId(2), default.clone()),
        Message::OutputDevice(OutputId(2), Device::Default)
    ));
    assert!(matches!(
        device::picked(OutputId(2), usb.clone()),
        Message::OutputDevice(OutputId(2), Device::Named { id, name })
            if id == "alsa:usb" && name == "USB Audio"
    ));
}
