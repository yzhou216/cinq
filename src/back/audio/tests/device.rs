// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::settle;
use crate::back::{
    Audio, Channels, Command, Device, Fault, OutputEdit, OutputId, READY_AHEAD, Workspace,
};

const MAIN: OutputId = OutputId(1);

fn problems(audio: &mut Audio, workspace: Workspace) -> Vec<(OutputId, Fault)> {
    audio.sync(workspace, READY_AHEAD);
    settle(audio);
    audio.problems()
}

/// Returns the fault of a device that is not there.  These tests need no audio
/// device, since no host of cpal is named cinq.
fn missing(name: &str) -> [(OutputId, Fault); 1] {
    let reason = format!("there is no audio device {name}");
    [(MAIN, Fault::Missing(reason))]
}

#[test]
fn output_on_a_device_that_is_not_there_tells_why_nothing_is_heard() {
    let mut audio = Audio::open(&Device::by_id("cinq:none"));
    assert_eq!(
        problems(&mut audio, Workspace::default()),
        missing("cinq:none")
    );
}

#[test]
fn routing_to_another_device_opens_it() {
    let mut audio = Audio::open(&Device::by_id("cinq:first"));
    problems(&mut audio, Workspace::default());
    audio.route(&Device::by_id("cinq:second"));
    assert_eq!(
        problems(&mut audio, Workspace::default()),
        missing("cinq:second")
    );
}

#[test]
fn output_on_a_named_device_goes_by_its_name_where_the_id_finds_none() {
    let named = Device::Named {
        id: "cinq:desk".to_owned(),
        name: "Desk".to_owned(),
    };
    let workspace = Workspace::default()
        .apply(Command::EditOutput(MAIN, OutputEdit::Device(named)))
        .apply(Command::EditOutput(
            MAIN,
            OutputEdit::Channels(Channels::Stereo(4, 5)),
        ));
    let mut audio = Audio::open(&Device::Default);
    assert_eq!(problems(&mut audio, workspace), missing("Desk"));
}

#[test]
fn outputs_on_one_device_fail_for_one_fault_whatever_their_channels() {
    let desk = Device::Named {
        id: "cinq:desk".to_owned(),
        name: "Desk".to_owned(),
    };
    let on_desk = |workspace: Workspace, id, channels| {
        workspace
            .apply(Command::EditOutput(id, OutputEdit::Device(desk.clone())))
            .apply(Command::EditOutput(id, OutputEdit::Channels(channels)))
    };
    let workspace = on_desk(Workspace::default(), MAIN, Channels::Stereo(0, 1))
        .apply(Command::add_output(1, 1));
    let other = workspace.outputs()[1].id;
    let found = problems(
        &mut Audio::open(&Device::Default),
        on_desk(workspace, other, Channels::Stereo(8, 9)),
    );
    let fault = missing("Desk")[0].1.clone();
    assert_eq!(found, [(MAIN, fault.clone()), (other, fault)]);
}

#[test]
fn devices_that_only_record_or_discard_are_not_listed() {
    use crate::back::audio::devices::device::plays;
    assert!(plays("alsa:hw:CARD=1,DEV=0", false));
    assert!(!plays("jack:input", true));
    assert!(!plays("alsa:null", false));
}
