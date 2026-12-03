// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;

use image::{Rgb, RgbImage};

use crate::{
    back::video::{
        decoder::{Picture, Sent},
        still,
    },
    testing::temporary,
};

/// Returns the bytes of an EXIF segment, as a JPEG file holds it, that
/// gives the orientation `orientation`
fn exif(orientation: u8) -> Vec<u8> {
    let tiff = [
        b"MM\0*".as_slice(),
        &[0, 0, 0, 8],
        &[0, 1],
        &[1, 0x12, 0, 3, 0, 0, 0, 1, 0, orientation, 0, 0],
        &[0, 0, 0, 0],
    ]
    .concat();
    let payload = [b"Exif\0\0".as_slice(), &tiff].concat();
    let length = u16::try_from(payload.len() + 2).expect("the segment is short");
    [&[0xFF, 0xE1][..], &length.to_be_bytes(), &payload].concat()
}

/// Returns the picture of a JPEG file of 16 by 8 pixels, red on the left
/// and blue on the right, that says it has `orientation`
fn photographed(orientation: u8) -> Picture {
    let directory = temporary();
    let path = directory.path().join("photo.jpg");
    RgbImage::from_fn(16, 8, |x, _| {
        if x < 8 {
            Rgb([255, 0, 0])
        } else {
            Rgb([0, 0, 255])
        }
    })
    .save(&path)
    .expect("the photograph can be written");
    let bytes = fs::read(&path).expect("the photograph can be read");
    fs::write(
        &path,
        [&bytes[..2], &exif(orientation), &bytes[2..]].concat(),
    )
    .expect("the photograph can be written");
    match still::start(path).iter().next() {
        Some(Sent::Picture(frame)) => frame.picture,
        _ => panic!("the picture comes first"),
    }
}

/// Returns the first channel of the pixel at `x` and `y` of `picture` that is
/// strong, as `'r'` or `'b'`
fn hue(picture: &Picture, x: u32, y: u32) -> char {
    let at = 4 * (y * picture.width + x) as usize;
    let [red, _, blue] = [0, 1, 2].map(|channel| picture.pixels[at + channel]);
    if red > 200 && blue < 80 {
        'r'
    } else if blue > 200 && red < 80 {
        'b'
    } else {
        '?'
    }
}

#[test]
fn photograph_that_its_file_says_was_taken_on_its_side_turns_upright() {
    // Orientations 3, 6, and 8 turn by a half, a quarter, and three
    // quarters of a turn clockwise, and the left of the photograph goes
    // to the right, the top, and the bottom
    let turned = |orientation| {
        let picture = photographed(orientation);
        (
            (picture.width, picture.height),
            hue(&picture, 0, 0),
            hue(&picture, picture.width - 1, picture.height - 1),
        )
    };
    assert_eq!(turned(1), ((16, 8), 'r', 'b'));
    assert_eq!(turned(3), ((16, 8), 'b', 'r'));
    assert_eq!(turned(6), ((8, 16), 'r', 'b'));
    assert_eq!(turned(8), ((8, 16), 'b', 'r'));
}
