// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;

use image::Rgba;

use super::{GO, showing, still::slide, synced};
use crate::back::{CueId, Kind, Media, Video};

#[test]
fn run_whose_picture_file_has_gone_since_it_loaded_ends_as_a_file_that_cannot_play() {
    let (_directory, path) = slide(Rgba([255, 0, 0, 255]));
    let loaded = showing(&path, Kind::Picture);
    fs::remove_file(&path).expect("the picture can be removed");
    let mut video = Video::default();
    let (ended, picture) = synced(&mut video, loaded.apply(GO));
    assert!(picture.is_none());
    let cue = ended.cue(CueId(1)).expect("the cue is there");
    assert_eq!(cue.media, Media::Failed("file not found".to_owned()));
    assert!(ended.active().is_empty());
}

#[test]
fn run_whose_picture_file_turned_into_garbage_since_it_loaded_ends_as_a_file_that_cannot_play() {
    let (_directory, path) = slide(Rgba([255, 0, 0, 255]));
    let loaded = showing(&path, Kind::Picture);
    fs::write(&path, b"not a picture at all").expect("the picture can be overwritten");
    let mut video = Video::default();
    let (ended, picture) = synced(&mut video, loaded.apply(GO));
    assert!(picture.is_none());
    let cue = ended.cue(CueId(1)).expect("the cue is there");
    assert!(matches!(cue.media, Media::Failed(_)), "{:?}", cue.media);
    assert!(ended.active().is_empty());
}
