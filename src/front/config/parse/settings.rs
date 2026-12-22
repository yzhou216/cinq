// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading the settings of the configuration file that lie outside its
//! keymaps: the address to listen on, the sound device, and the readiness
//! of cues

use std::{
    net::{IpAddr, SocketAddr},
    num::IntErrorKind,
};

use toml::de::{DeTable, DeValue};

use super::{Problem, spanned};
use crate::back::{Destination, Device, READY_AHEAD};

/// Returns the address that `osc_listen` gives, or none to listen to
/// nothing, with a problem when the setting is not an IP address and a
/// port above 0.  A host name is not taken, since it could name no
/// address or several.
pub(super) fn osc_listen(table: &DeTable) -> (Option<SocketAddr>, Option<Problem>) {
    let Some((value, span)) = table.get("osc_listen").map(spanned) else {
        return (None, None);
    };
    match value.as_str().and_then(socket_address) {
        Some(address) => (Some(address), None),
        None => (None, Some(Problem::at(span, osc_listen_fault(value)))),
    }
}

/// Returns what to say of the value of `osc_listen` that is no address to
/// listen on
fn osc_listen_fault(value: &DeValue) -> &'static str {
    match value {
        // Settings are read as written, so the space is the problem
        DeValue::String(text) if socket_address(text.trim()).is_some() => {
            "osc_listen should be IP:port, with no space around it"
        }
        DeValue::String(text) if is_host_name(text.trim()) => {
            "osc_listen should be IP:port, not a host name"
        }
        _ => "osc_listen should be IP:port, as 127.0.0.1:53000",
    }
}

fn socket_address(text: &str) -> Option<SocketAddr> {
    text.parse::<SocketAddr>()
        .ok()
        .filter(|address| address.port() > 0)
}

/// Returns whether `text` is a host name and a port, which `osc_listen` does
/// not take, as against an IP address with a bad port or none
fn is_host_name(text: &str) -> bool {
    text.rsplit_once(':').is_some_and(|(host, port)| {
        Destination::port_is_valid(port)
            && host.parse::<IpAddr>().is_err()
            && !host.starts_with('[')
    })
}

/// Returns the device of the ID that `audio_device` gives, or the default
/// device, with a problem when the setting is not a string that could be
/// an ID.  Whether a device has that ID shows only as the device opens.
pub(super) fn audio_device(table: &DeTable) -> (Device, Option<Problem>) {
    match table.get("audio_device").map(spanned) {
        Some((DeValue::String(id), _)) if !id.is_empty() => (Device::by_id(id), None),
        Some((_, span)) => {
            let bad = "audio_device should be an ID that cinq --audio-devices lists";
            (Device::Default, Some(Problem::at(span, bad)))
        }
        None => (Device::Default, None),
    }
}

/// Returns the seconds that `ready_ahead` sets, or the default with a
/// problem when the setting is not a number, 0 or more
pub(super) fn ready_ahead(table: &DeTable) -> (f64, Option<Problem>) {
    let Some((value, span)) = table.get("ready_ahead").map(spanned) else {
        return (READY_AHEAD, None);
    };
    let seconds = match value {
        DeValue::Integer(whole) => match i128::from_str_radix(whole.as_str(), whole.radix()) {
            Ok(whole) => Some(whole as f64),
            // Past what any integer type holds, a number of seconds that
            // no show reaches, so it saturates as a float does
            Err(error) if *error.kind() == IntErrorKind::PosOverflow => Some(f64::MAX),
            Err(_) => None,
        },
        DeValue::Float(fraction) => fraction.as_str().parse().ok(),
        _ => None,
    };
    if let Some(seconds) = seconds.filter(|seconds| (0.0..=f64::MAX).contains(seconds)) {
        return (seconds, None);
    }
    let bad = "ready_ahead should be a number of seconds, 0 or more";
    (READY_AHEAD, Some(Problem::at(span, bad)))
}
