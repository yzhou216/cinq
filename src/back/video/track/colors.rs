// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Colors that a track declares: in the colr box of its description, else in
//! the VUI of its sequence parameter set

#[cfg(test)]
mod tests;

use mp4_atom::{Codec, Colr, Trak};
use rust_h264::nal::{NalUnit, NalUnitType, SpsInfo, parse_sps_info};
use yuv::YuvStandardMatrix;

use crate::back::video::decoder::Declared;

/// Returns what `trak`, whose parameter sets are `sets`, declares of its
/// colors.  The colr box comes first, as a player that reads the file does
/// before it reads the stream, and a matrix that it leaves unspecified is
/// the one of the set.
pub(super) fn declared(trak: &Trak, sets: &[NalUnit<'_>]) -> Declared {
    let colr = trak
        .mdia
        .minf
        .stbl
        .stsd
        .codecs
        .iter()
        .find_map(|codec| match codec {
            Codec::Avc1(avc) => Some(&avc.colr),
            Codec::Avc3(avc) => Some(&avc.colr),
            _ => None,
        });
    let sps = sets
        .iter()
        .filter(|unit| unit.nal_unit_type == NalUnitType::Sps)
        .find_map(|unit| parse_sps_info(unit).ok());
    resolved(colr.map_or(&[], Vec::as_slice), sps)
}

fn resolved(colr: &[Colr], sps: Option<SpsInfo>) -> Declared {
    // Matrix and range of the box, though the nclc box of QuickTime holds no
    // range, which then comes from the set
    let file = colr.iter().find_map(|colr| match *colr {
        Colr::Nclx {
            matrix_coefficients,
            full_range_flag,
            ..
        } => Some((matrix_coefficients, Some(full_range_flag))),
        Colr::Nclc {
            matrix_coefficients,
            ..
        } => Some((matrix_coefficients, None)),
        _ => None,
    });
    Declared {
        matrix: file
            .and_then(|(matrix, _)| standard(matrix))
            .or_else(|| sps.and_then(|sps| standard(sps.matrix.into()))),
        full_range: file
            .and_then(|(_, full)| full)
            .unwrap_or_else(|| sps.is_some_and(|sps| sps.full_range)),
    }
}

/// Codes of matrix coefficients as H.273 numbers them, of which the standards
/// that name a matrix of YCbCr are
const BT709: u16 = 1;
const FCC: u16 = 4;
const BT470BG: u16 = 5;
const SMPTE170M: u16 = 6;
const SMPTE240M: u16 = 7;
const BT2020: u16 = 9;

/// Returns the matrix that a code of matrix coefficients names, none for the
/// codes that name no matrix of YCbCr, or that leave it unspecified
fn standard(code: u16) -> Option<YuvStandardMatrix> {
    match code {
        BT709 => Some(YuvStandardMatrix::Bt709),
        FCC => Some(YuvStandardMatrix::Fcc),
        BT470BG | SMPTE170M => Some(YuvStandardMatrix::Bt601),
        SMPTE240M => Some(YuvStandardMatrix::Smpte240),
        BT2020 => Some(YuvStandardMatrix::Bt2020),
        _ => None,
    }
}
