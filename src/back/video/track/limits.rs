// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the H.264 of a track must be for the decoder to take it, which a
//! crafted file may break, so that the decoder does not meet it
//!
//! The profile of the track must be one that the pictures of the decoder
//! can hold, and none of its parameter sets, whether in the description of
//! the track or in a sample, may declare a picture larger than any level of
//! H.264 allows.

use mp4_atom::Avcc;
use rust_h264::nal::{NalUnit, NalUnitType, parse_avcc, parse_sps_info};

use super::{PARAMETER_LENGTH, tables::parameters};

/// Profile indications of H.264, as its specification numbers them
const BASELINE: u8 = 66;
const MAIN: u8 = 77;
const HIGH: u8 = 100;

/// Profiles of H.264 that play: Baseline, Main, and High, which hold eight
/// bits for each color and share the colors among four pixels, as the
/// pictures that the decoder turns into RGBA do
const PROFILES: [u8; 3] = [BASELINE, MAIN, HIGH];

const TOO_LARGE: &str = "holds H.264 video larger than any level of H.264 allows";

/// Pixels of the largest picture that a level of H.264 allows, which level
/// 6.2 sets, as 139264 macroblocks of 16 by 16 fill
const LARGEST: u64 = 139_264 * 256;

/// Returns the parameter sets of the track whose configuration is `avc`,
/// each after its length in [`PARAMETER_LENGTH`] bytes, or why the track
/// cannot play
pub(super) fn accepted(avc: &Avcc) -> Result<Vec<u8>, String> {
    if !PROFILES.contains(&avc.avc_profile_indication) {
        return Err("holds H.264 video of a profile other than Baseline, Main, or High".to_owned());
    }
    let parameters = parameters(avc);
    within_levels(&parse_avcc(&parameters, PARAMETER_LENGTH)).map(|()| parameters)
}

/// Returns an error unless every sequence parameter set among `units`
/// declares a picture that a level allows, as one with a damaged size does
/// not.  The decoder makes the picture as large as the set says, up to 16384
/// pixels each way, which takes gigabytes, before it reads a sample.
pub(in crate::back::video) fn within_levels(units: &[NalUnit<'_>]) -> Result<(), String> {
    units
        .iter()
        .filter(|unit| unit.nal_unit_type == NalUnitType::Sps)
        .filter_map(|unit| parse_sps_info(unit).ok())
        .all(|sps| u64::from(sps.coded_width) * u64::from(sps.coded_height) <= LARGEST)
        .then_some(())
        .ok_or_else(|| TOO_LARGE.to_owned())
}
