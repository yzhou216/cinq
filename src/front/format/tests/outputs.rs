// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::back::{Change, Channels, Device, Output};

/// Returns what the status bar tells of a change from the outputs `before` to `after`
fn outputs(before: Vec<Output>, after: Vec<Output>) -> String {
    let workspace = fresh(vec![]);
    change(
        &workspace,
        &Change::Outputs {
            before,
            after,
            setting: None,
            cut: false,
            pasted: false,
            anchor: None,
        },
    )
    .to_string()
}

#[test]
fn outputs_that_came_and_went_at_once_are_told_as_changed() {
    assert_eq!(
        outputs(
            vec![Output::main(OutputId(1))],
            vec![Output::main(OutputId(2))]
        ),
        "changed the outputs"
    );
}

#[test]
fn an_edit_of_an_output_is_told_by_the_setting_that_differs() {
    let main = Output::main(OutputId(1));
    let told = |edited: Output| outputs(vec![main.clone()], vec![edited]);
    assert_eq!(
        told(Output {
            name: "Pit".to_owned(),
            ..main.clone()
        }),
        "renamed Main to Pit"
    );
    assert_eq!(
        told(Output {
            device: Device::Named {
                id: "alsa:x".to_owned(),
                name: "X".to_owned(),
            },
            ..main.clone()
        }),
        "changed the device of Main"
    );
    assert_eq!(
        told(Output {
            channels: Channels::Mono(2),
            ..main.clone()
        }),
        "changed the channels of Main"
    );
    assert_eq!(
        told(Output {
            new_cues: None,
            ..main.clone()
        }),
        "changed what new cues send to Main"
    );
}

#[test]
fn outputs_that_differ_in_nothing_are_told_as_changed_all_the_same() {
    let main = Output::main(OutputId(1));
    assert_eq!(
        outputs(vec![main.clone()], vec![main]),
        "changed the outputs"
    );
}
