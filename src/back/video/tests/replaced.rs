// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use image::{Rgba, RgbaImage};

use super::{GO, patiently, readied, showing, still::slide, synced};
use crate::{
    back::{CueId, Kind, Load, Video, Workspace},
    testing::load_files,
};

#[test]
fn picture_made_ready_ahead_follows_its_file_when_the_file_is_replaced_before_go() {
    let (_directory, path) = slide(Rgba([255, 0, 0, 255]));
    let mut video = Video::default();
    let waiting = readied(&mut video, showing(&path, Kind::Picture));
    // Hold the player until it has decoded the red picture, without taking
    // the picture from it
    let (made, player) = video
        .ready
        .remove(&CueId(1))
        .expect("the picture is made ready");
    let player = patiently(player, |player| {
        let (player, _) = player.advanced(-1.0).expect("the picture decodes");
        let decoded = player.next_due().is_some();
        (player, decoded)
    });
    video.ready.insert(CueId(1), (made, player));
    // Another size, so that the stamp of the file differs whatever the
    // granularity of its time
    RgbaImage::from_pixel(5, 3, Rgba([0, 0, 255, 255]))
        .save(&path)
        .expect("the picture can be replaced");
    // The media watch finds the change and the cue reads the file again
    let reread = load_files(Load::all(&waiting, waiting.to_recheck()));
    let waiting = reread.into_iter().fold(waiting, Workspace::apply);
    let (_, picture) = synced(&mut video, waiting.apply(GO));
    let (_, picture) = picture.expect("the picture comes due");
    assert_eq!(picture.pixels[..4], [0, 0, 255, 255]);
}
