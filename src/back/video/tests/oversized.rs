// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;

use image::{ImageBuffer, Rgba};

use super::still::slide;
use crate::{
    back::video::{
        decoder::Sent,
        probe_still,
        still::{self, TOO_LARGE},
    },
    testing::temporary,
};

/// Returns the PNG `png` with its header declaring a picture of `width` by
/// `height` pixels, and the checksum of the header made right
fn declared(png: &[u8], width: u32, height: u32) -> Vec<u8> {
    let header = [
        &png[12..16],
        &width.to_be_bytes(),
        &height.to_be_bytes(),
        &png[24..29],
    ]
    .concat();
    let checksum = !header.iter().fold(!0_u32, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |crc, _| {
            (crc >> 1) ^ (0xEDB8_8320 * (crc & 1))
        })
    });
    [&png[..12], &header, &checksum.to_be_bytes(), &png[33..]].concat()
}

#[test]
fn picture_whose_header_declares_more_pixels_than_memory_holds_cannot_show() {
    let (_directory, path) = slide(Rgba([0, 0, 0, 255]));
    let png = fs::read(&path).expect("the picture can be read");
    fs::write(&path, declared(&png, 65535, 65535)).expect("the picture can be written");
    assert_eq!(probe_still(&path), Err(TOO_LARGE.to_owned()));
    // Decoding it asked the allocator for 16 GB, which ended cinq
    let sent: Vec<Sent> = still::start(path).iter().collect();
    assert!(
        matches!(sent.as_slice(), [Sent::Failed(reason)] if reason == TOO_LARGE),
        "the pass fails without a picture"
    );
}

#[test]
fn picture_of_the_most_pixels_that_fit_in_512_mebibytes_of_rgba_shows_and_one_row_more_cannot() {
    let (_directory, path) = slide(Rgba([0, 0, 0, 255]));
    let png = fs::read(&path).expect("the picture can be read");
    // 128 Mi pixels, which the manual calls 134 million
    fs::write(&path, declared(&png, 16384, 8192)).expect("the picture can be written");
    assert_eq!(probe_still(&path), Ok(()));
    fs::write(&path, declared(&png, 16384, 8193)).expect("the picture can be written");
    assert_eq!(probe_still(&path), Err(TOO_LARGE.to_owned()));
}

#[test]
fn picture_of_16_bit_rgba_that_decodes_past_512_mebibytes_cannot_show_though_its_pixels_fit() {
    let directory = temporary();
    let path = directory.path().join("deep.png");
    ImageBuffer::from_pixel(4, 2, Rgba([0_u16, 0, 0, u16::MAX]))
        .save(&path)
        .expect("the picture can be written");
    let png = fs::read(&path).expect("the picture can be read");
    // 82 million pixels, under the limit of 134 million, but 625 MiB decoded
    fs::write(&path, declared(&png, 16384, 5000)).expect("the picture can be written");
    assert_eq!(probe_still(&path), Err(TOO_LARGE.to_owned()));
    let sent: Vec<Sent> = still::start(path).iter().collect();
    assert!(
        matches!(sent.as_slice(), [Sent::Failed(reason)] if reason == TOO_LARGE),
        "the pass fails without decoding"
    );
}

#[test]
fn picture_of_8_bit_rgba_of_the_same_size_still_shows() {
    let (_directory, path) = slide(Rgba([0, 0, 0, 255]));
    let png = fs::read(&path).expect("the picture can be read");
    fs::write(&path, declared(&png, 16384, 5000)).expect("the picture can be written");
    assert_eq!(probe_still(&path), Ok(()));
}
