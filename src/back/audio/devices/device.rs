// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Audio devices, which the configuration file names by the IDs that cpal
//! gives them, since devices on ALSA share names: a dozen of them can be
//! named after one sound card
//!
//! The devices of every host that cpal was built with are listed, those of
//! the default host first, as JACK's follow ALSA's on GNU/Linux.  A host
//! that is not running, as JACK without its server, lists nothing.

use std::str::FromStr;

use kira::backend::cpal::cpal::{
    self, Device, DeviceDirection, DeviceId, Host,
    traits::{DeviceTrait, HostTrait},
};

/// Audio device that sound can play on, as the system lists it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedDevice {
    /// ID that cpal gives the device, by which config.toml names it
    pub id: String,
    /// Name that the system gives the device, or empty where it gives none
    pub name: String,
}

/// Returns each audio device that sound can play on, or why those of the
/// default host cannot be listed
pub fn devices() -> Result<Vec<ListedDevice>, String> {
    let default = cpal::default_host();
    let first = listed(&default).map_err(|error| error.to_string())?;
    // A host that cannot start or list, as JACK without its server, has no
    // devices to give, which is no failure of the list
    let others = cpal::available_hosts()
        .into_iter()
        .filter(|id| *id != default.id())
        .filter_map(|id| cpal::host_from_id(id).ok())
        .flat_map(|host| listed(&host).unwrap_or_default());
    Ok(first.into_iter().chain(others).collect())
}

/// Returns the devices of `host` that sound can play on, leaving out those
/// that tell that they only record, as JACK's input does, which cpal lists
/// among the outputs as well, and the null device of ALSA
fn listed(host: &Host) -> Result<Vec<ListedDevice>, cpal::Error> {
    Ok(host
        .output_devices()?
        .filter_map(|device| {
            let id = device.id().ok()?.to_string();
            let description = device.description().ok();
            let records = description
                .as_ref()
                .is_some_and(|description| description.direction() == DeviceDirection::Input);
            let name =
                description.map_or_else(String::new, |description| description.name().to_owned());
            plays(&id, records).then_some(ListedDevice { id, name })
        })
        .collect())
}

/// Returns whether a device of `id`, which `records` alone if it tells so,
/// is one to list: not one that only records, and not the null device of
/// ALSA, which takes any sound and plays none, so that choosing it by
/// mistake would silence a show with no warning
pub(in crate::back::audio) fn plays(id: &str, records: bool) -> bool {
    !records && id != "alsa:null"
}

/// Returns the audio device whose ID is `id`, or else the only device of
/// [`devices`] named `name`, unless `name` is empty, as on a machine that
/// gives the device another ID, or why there is none.  Two devices of one
/// name are told apart by ID alone.
pub(in crate::back::audio) fn find(id: &str, name: &str) -> Result<Device, String> {
    let name = Some(name).filter(|name| !name.is_empty());
    let by_id = |id: &str| {
        let parsed = DeviceId::from_str(id).ok()?;
        cpal::host_from_id(parsed.host())
            .ok()?
            .device_by_id(&parsed)
    };
    let named = || {
        let name = name?;
        let listed = devices().ok()?;
        let mut alike = listed.iter().filter(|listed| listed.name == name);
        let found = alike.next()?;
        alike.next().is_none().then(|| by_id(&found.id)).flatten()
    };
    by_id(id).or_else(named).ok_or_else(|| {
        let named = name.unwrap_or(id);
        format!("there is no audio device {named}")
    })
}
