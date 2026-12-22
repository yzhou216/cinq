// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Options of the lists of audio devices, the default first
//!
//! Each device goes by its name, and by its ID as well where several
//! devices share the name, as the devices of one sound card do on ALSA.
//! Each list asks for the devices afresh as it opens, so that a device
//! plugged in since shows.  The default goes by the name that each list
//! gives it, since the default of an output is the device that the
//! sidebar chooses, and the default of the sidebar is that of the system.

#[cfg(test)]
mod tests;

use std::{fmt, iter};

use super::outputs;
use crate::{
    back::{Device, ListedDevice},
    front::App,
};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Choice {
    /// Device that the option chooses, with its name as the system gives it
    pub(super) device: Device,
    label: String,
}

impl fmt::Display for Choice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.label)
    }
}

/// Returns the default, labeled `default`, then `devices`, by the ID and
/// the name of each
pub(super) fn choices(devices: &[ListedDevice], default: &str) -> Vec<Choice> {
    let shared = |name: &str| devices.iter().filter(|other| other.name == name).count() > 1;
    let default = Choice {
        device: Device::Default,
        label: default.to_owned(),
    };
    let listed = devices.iter().map(|ListedDevice { id, name }| Choice {
        device: Device::Named {
            id: id.clone(),
            name: name.clone(),
        },
        label: if name.is_empty() {
            id.clone()
        } else if shared(name) {
            format!("{name} ({id})")
        } else {
            name.clone()
        },
    });
    iter::once(default).chain(listed).collect()
}

/// Returns the option of `options` that `device` chooses: the default, the
/// device of its ID, or else the only device of its name, as the sound
/// output finds the device of a show made on a machine that gives it
/// another ID
pub(super) fn chosen<'a>(options: &'a [Choice], device: &Device) -> Option<&'a Choice> {
    let named = |name: &str| {
        let mut alike = options.iter().filter(|option| match &option.device {
            Device::Named { name: other, .. } => other == name,
            Device::Default => false,
        });
        alike.next().filter(|_| alike.next().is_none())
    };
    options
        .iter()
        .find(|option| option.device.same_as(device))
        .or_else(|| match device {
            Device::Named { name, .. } if !name.is_empty() => named(name),
            _ => None,
        })
}

/// Returns what the default option of the Device list of an output reads,
/// with the choice of the Default device list in the sidebar in words, as
/// in `Default device (System default)`, so that it tells which device an
/// output on the default plays on
pub(super) fn default_label(app: &App) -> String {
    let chosen = &app.config.sound.device;
    let name = choices(app.devices.listed(), "System default")
        .into_iter()
        .find(|option| option.device.same_as(chosen))
        .map_or_else(
            || chosen.id().unwrap_or_default().to_owned(),
            |option| option.to_string(),
        );
    format!("Default device ({name})")
}

/// Returns what a warning or an output calls `device`: the ID of the device
/// that the Default device list chooses where it is the default, so that the
/// text names what to fix
pub(super) fn named(app: &App, device: &Device) -> String {
    match device {
        Device::Default => default_label(app),
        device @ Device::Named { .. } => outputs::device(device).to_owned(),
    }
}
