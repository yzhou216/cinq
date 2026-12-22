// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Picture of a picture cue, which a thread of its own decodes from its
//! file, in PNG or JPEG
//!
//! The picture turns upright as its file tells, as a photograph taken on
//! its side does, and lies on black where it is not wholly opaque, as the
//! stage window shows it, since each picture there hides those under it.

use std::{
    convert,
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    thread,
};

use image::{DynamicImage, ImageDecoder, ImageError, ImageReader};

use super::decoder::{Frame, Picture, Sent};
use crate::{
    back::failure::unreadable,
    survive::{self, Worker},
};

pub(super) const NO_PICTURE: &str = "holds no PNG or JPEG picture";

pub(super) const TOO_LARGE: &str = "holds a picture too large to show";

/// Pixels of the largest picture, which take 512 MiB in RGBA, as many bytes
/// as the image crate lets a decoder hold by default.  Reading a decoder
/// out of a file skips that limit, so that a file whose header names 65535
/// pixels each way would make the thread ask for 16 GB, and the allocator
/// would end cinq when it fails.  The limit counts pixels, so it bounds the
/// RGBA copy, while `LARGEST_DECODED` bounds the buffer that precedes it.
const LARGEST: u64 = 128 << 20;

/// Bytes of the largest buffer that a decoder fills, as the header reports
/// them, which is the default limit of the image crate.  With `LARGEST`, it
/// keeps the peak of a picture under 1 GiB, as a 16-bit RGBA picture just
/// under the pixel limit would decode to about 1 GiB before its RGBA copy.
const LARGEST_DECODED: u64 = 512 << 20;

/// Reads the header of the picture file at `path`, without decoding its
/// picture, or tells why the picture cannot show
pub(in crate::back) fn probe(path: &Path) -> Result<(), String> {
    header(path).map(drop)
}

pub(super) fn start(path: PathBuf) -> Receiver<Sent> {
    let (sender, picture) = mpsc::channel();
    thread::spawn(move || {
        // Player that would take them may have gone since, and the guard
        // survives zune-jpeg, whose AVX2 inverse DCT can panic in debug builds
        let _ = match survive::survived(Worker::PictureDecoder, || decoded(&path))
            .and_then(convert::identity)
        {
            Ok(picture) => sender
                .send(Sent::Picture(Frame { at: 0.0, picture }))
                .and_then(|()| sender.send(Sent::Ended)),
            Err(reason) => sender.send(Sent::Failed(reason)),
        };
    });
    picture
}

fn decoded(path: &Path) -> Result<Picture, String> {
    let mut decoder = header(path)?;
    let orientation = decoder.orientation().map_err(reason)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(reason)?;
    image.apply_orientation(orientation);
    Ok(laid(image))
}

/// Returns the RGBA picture of `image`, laid on black where it is not wholly
/// opaque.  Each step consumes its buffer, so that at most the decoded image
/// and one RGBA buffer are held, rather than a copy for each step.
pub(super) fn laid(image: DynamicImage) -> Picture {
    let opaque = !image.color().has_alpha();
    let rgba = image.into_rgba8();
    let (width, height) = rgba.dimensions();
    let pixels = rgba.into_raw();
    Picture {
        width,
        height,
        pixels: if opaque { pixels } else { on_black(pixels) },
    }
}

/// Reads the header of the picture file at `path`, and returns its decoder
/// unless the picture is too large to hold, decoded or in RGBA
fn header(path: &Path) -> Result<impl ImageDecoder, String> {
    let decoder = opened(path)?.into_decoder().map_err(reason)?;
    let (width, height) = decoder.dimensions();
    (u64::from(width) * u64::from(height) <= LARGEST && decoder.total_bytes() <= LARGEST_DECODED)
        .then_some(decoder)
        .ok_or_else(|| TOO_LARGE.to_owned())
}

/// Opens the picture file at `path`, in the format that its first bytes
/// tell rather than the one that its name tells, or tells why it cannot be
/// read
fn opened(path: &Path) -> Result<ImageReader<BufReader<File>>, String> {
    File::open(path)
        .map(|file| ImageReader::new(BufReader::new(file)))
        .and_then(ImageReader::with_guessed_format)
        .map_err(unreadable)
}

fn on_black(mut pixels: Vec<u8>) -> Vec<u8> {
    pixels
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .for_each(|[red, green, blue, alpha]| {
            let laid = |value: u8| {
                u8::try_from(u16::from(value) * u16::from(*alpha) / 255).unwrap_or(u8::MAX)
            };
            (*red, *green, *blue, *alpha) = (laid(*red), laid(*green), laid(*blue), u8::MAX);
        });
    pixels
}

fn reason(error: ImageError) -> String {
    match error {
        ImageError::Unsupported(_) => NO_PICTURE.to_owned(),
        ImageError::IoError(error) => unreadable(error),
        _ => error.to_string(),
    }
}
