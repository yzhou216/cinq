// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use strum::VariantArray;

use super::*;
use crate::back::{
    Channels, Device, Instrument, InstrumentId, Medium, Output, OutputId, Sends, cue::Seconds,
};

fn instrument(id: u32, universe: u16, address: u16) -> Instrument {
    Instrument {
        id: InstrumentId(id),
        name: format!("Par \"{id}\""),
        universe,
        address,
    }
}

/// Returns a cue of `kind` at `depth` with each setting that a show file
/// keeps for its kind set apart from the value that reading a file without
/// the setting gives, and each other setting at that value.  The struct
/// literal names every field of [`Cue`], so that a field added to it does
/// not compile here until the test sets it, and fails the test until the
/// show file keeps it.
fn every_setting(id: u32, kind: Kind, depth: u8) -> Cue {
    let plays = kind.plays_file();
    let played = |seconds: f32| {
        if plays {
            Seconds::from(seconds)
        } else {
            Seconds::default()
        }
    };
    let only = |of: Kind, text: &str| {
        if kind == of {
            text.to_owned()
        } else {
            String::new()
        }
    };
    Cue {
        id: CueId(id),
        number: id.to_string(),
        kind,
        name: format!("{kind} cue"),
        file: match kind.medium() {
            Some(Medium::Sound) => "sounds/rain.ogg",
            Some(Medium::Video) => "movie.mp4",
            Some(Medium::Picture) => "slide.png",
            None => "",
        }
        .to_owned(),
        media: Media::Unloaded,
        seen: None,
        start: played(1.5),
        end: played(20.0),
        looping: plays,
        loop_start: played(3.0),
        loop_end: played(10.0),
        depth,
        collapsed: kind == Kind::Group,
        target: kind.has_target().then_some(CueId(1)),
        pre_wait: Seconds::from(0.25),
        duration: Seconds::from(if kind.has_duration() { 3.25 } else { 0.0 }),
        post_wait: Seconds::from(1.5),
        advance: if id.is_multiple_of(2) {
            Advance::Follow
        } else {
            Advance::Continue
        },
        notes: format!("Notes of the {kind} cue"),
        level: if kind.has_level() { -6.5 } else { 0.0 },
        // Fade cues stop their target unless told not to, and others never do
        stop_target: false,
        sends: plays.then(|| [(OutputId(1), -3.5), (OutputId(2), -12.0)].into()),
        lights: if kind == Kind::Light {
            [(InstrumentId(1), 50.0), (InstrumentId(2), 100.0)].into()
        } else {
            BTreeMap::new()
        },
        destination: only(Kind::Network, "10.101.100.20:3037"),
        message: only(Kind::Network, "/eos/cue/1/fire"),
    }
}

/// Returns a show with a list of a cue of every kind, each with every
/// setting that its kind keeps, a list with an audio cue that has a loop
/// section that it does not loop and no sends and a video cue that plays at
/// 0 dB to the end of its file and sends to no output, an empty list, two
/// outputs, and two instruments
fn everything() -> Workspace {
    let cues = Kind::VARIANTS
        .iter()
        .zip(1..)
        .enumerate()
        .map(|(row, (&kind, id))| {
            // Cues below the group lie in it
            let depth = u8::from(Kind::VARIANTS[..row].contains(&Kind::Group));
            every_setting(id, kind, depth)
        })
        .collect();
    let vamp = Cue {
        number: String::new(),
        name: "Rain \"loud\"\nand\tsoft \\ \u{1}".to_owned(),
        file: "vamp.ogg".to_owned(),
        looping: false,
        notes: "two\nlines \u{2028} and a note".to_owned(),
        sends: None,
        ..every_setting(101, Kind::Audio, 0)
    };
    let nowhere = Cue {
        end: Seconds::default(),
        level: 0.0,
        sends: Some(Sends::default()),
        ..every_setting(102, Kind::Video, 0)
    };
    Workspace::new(vec![
        CueList::new("Main", cues),
        CueList::new("Pre\"show", vec![vamp, nowhere]),
        CueList::new("Empty", Vec::new()),
    ])
    .directory("/show")
    .with_outputs(vec![
        Output {
            id: OutputId(1),
            name: "House \"L\"".to_owned(),
            device: Device::Named {
                id: "alsa:1".to_owned(),
                name: "Interface".to_owned(),
            },
            channels: Channels::Stereo(2, 3),
            new_cues: Some(-6.0),
        },
        Output {
            id: OutputId(2),
            name: "Sub.woofer".to_owned(),
            device: Device::Default,
            channels: Channels::Mono(7),
            new_cues: None,
        },
    ])
    .with_patch(vec![instrument(1, 1, 1), instrument(2, 3, 512)])
}

#[test]
fn show_with_every_kind_of_cue_reads_back_as_it_was() {
    let saved = everything();
    let text = shown(&saved);
    let read = read_back(&text);
    assert_eq!(read.outputs(), saved.outputs());
    assert_eq!(read.patch(), saved.patch());
    assert_eq!(read.next_cue_id(), Some(CueId(103)));
    assert_eq!(read.lists().len(), saved.lists().len());
    read.lists()
        .iter()
        .zip(saved.lists())
        .for_each(|(read, saved)| {
            assert_eq!((&read.name, read.standby), (&saved.name, saved.standby));
            assert_eq!(read.cues, saved.cues);
        });
    // Keys that a file keeps in the order that its manual page shows
    [
        "file = \"sounds/rain.ogg\"\nstart = 1.5\nend = 20.0\nloop = true\nloop_start = 3.0\nloop_end = 10.0\n",
        "kind = \"video\"\nname = \"Video cue\"\nfile = \"movie.mp4\"\nstart = 1.5\nend = 20.0\nloop = true\nloop_start = 3.0\nloop_end = 10.0\npre_wait = 0.25\npost_wait = 1.5\nadvance = \"follow\"\nlevel = -6.5\nnotes = \"Notes of the Video cue\"\n",
        "kind = \"fade\"\nname = \"Fade cue\"\ntarget = 1\npre_wait = 0.25\nduration = 3.25\npost_wait = 1.5\nadvance = \"continue\"\nlevel = -6.5\nstop_target = false\nnotes = \"Notes of the Fade cue\"\n",
        "file = \"movie.mp4\"\nstart = 1.5\nloop = true\n",
        "advance = \"follow\"\nlevel = 0.0\nnotes = \"Notes of the Video cue\"\n",
        "kind = \"devamp\"\nname = \"Devamp cue\"\ntarget = 1\n",
        "destination = \"10.101.100.20:3037\"\nmessage = \"/eos/cue/1/fire\"\n",
    ]
    .into_iter()
    .for_each(|keys| assert!(text.contains(keys), "{keys}\n{text}"));
}
