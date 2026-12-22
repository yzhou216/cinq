// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Threads that decode the clip of one run of a video cue, a pass through
//! the clip each, a few pictures ahead of the clock of the run
//!
//! A pass plays a stretch of the file, which is the whole clip for a clip
//! that does not loop, and which [`Pass`] tells for one that does: from its
//! start to the end of its loop, then round its loop, then from the end of
//! its loop to its end once a devamp cue has let it go.  It starts a decoder
//! at the last sync sample before the start of its stretch that shows no
//! later than the first picture of the stretch, and decodes from there to
//! the last sample that shows before its end.  Each sample holds a picture,
//! which the decoder finishes as soon as it has read the sample rather than
//! once the next picture starts, since a sample that fails to decode would
//! otherwise take the picture before it along.  The pictures go out in the
//! order they show, which [`order`] keeps, each at the time of its own
//! sample, and those before the start of the stretch are let go without
//! turning them into RGBA, which [`color`] turns the rest into, upright as
//! [`turn`] tells.  A pass ends by telling its player that it has sent every
//! picture, or why its picture cannot play, as a pass that decodes no picture
//! cannot, and it stops decoding as soon as its player has gone.  Each pass
//! opens its file and reads the index of its track anew, which takes a long
//! file a moment, hidden for a clip that loops by the pass that decodes ahead.

mod color;
mod order;
mod turn;

use std::{
    path::{Path, PathBuf},
    sync::{
        Weak,
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
};

use rust_h264::{
    decoder::{ChromaFormat, Decoder, Frame as Decoded},
    nal::NalUnit,
};

use super::track::{Span, Track, within_levels};
use crate::{
    back::Pass,
    survive::{self, Worker},
};
pub(super) use color::Declared;
pub use color::Picture;
use color::rgba;
use order::Order;
pub(super) use turn::Turn;

/// Pictures that the thread of a pass decodes ahead of the clock of its
/// run, besides the one it holds as it waits to send it: enough to ride out
/// the slowest to decode, such as those that start a group of pictures, and
/// few enough to keep memory small, as a picture of 1080p takes 8 MB
const AHEAD: usize = 2;

/// Most pictures that may wait for earlier shows.  H.264 holds back at most
/// 16, so that a file that needs more is damaged, and keeping them all would
/// take memory without end.
const REORDER: usize = 32;

/// Why the picture of a file that holds H.264 cannot play, when the decoder
/// decodes none of it
pub(super) const UNDECODABLE: &str = "its picture cannot be decoded";

/// Picture due at `at` seconds of the clip played, counting every pass of
/// a clip that loops
pub(super) struct Frame {
    pub(super) at: f64,
    pub(super) picture: Picture,
}

pub(super) enum Sent {
    Picture(Frame),
    /// Pass is over, and every picture of it has been sent
    Ended,
    Failed(String),
}

/// Why decoding stops before the end of the pass
pub(super) enum Stop {
    /// Player of the run has gone, along with the way to it
    Gone,
    Failed(String),
}

/// Starts decoding `pass` through the clip of the video file at `path` on a
/// thread of its own, for the player whose life `player` watches, and
/// returns the way to its pictures.  The thread ends once it has decoded
/// the pass, or once the player has gone.
pub(super) fn start(path: PathBuf, pass: Pass, player: Weak<()>) -> Receiver<Sent> {
    let (sender, pictures) = mpsc::sync_channel(AHEAD);
    thread::spawn(move || {
        if let Some(end) = concluded(|| decoded(&path, pass, &sender, &player)) {
            // Player that would hear of it may have gone since
            let _ = sender.send(end);
        }
    });
    pictures
}

/// Returns how a pass ends that `work` decodes, or nothing when the player
/// has gone.  A panic in the decoder fails the pass like a damaged file
/// rather than leaving the player to wait for pictures that never come.
pub(super) fn concluded(work: impl FnOnce() -> Result<usize, Stop>) -> Option<Sent> {
    match survive::survived(Worker::VideoDecoder, work) {
        Ok(Ok(0)) | Err(_) => Some(Sent::Failed(UNDECODABLE.to_owned())),
        Ok(Ok(_)) => Some(Sent::Ended),
        Ok(Err(Stop::Failed(reason))) => Some(Sent::Failed(reason)),
        Ok(Err(Stop::Gone)) => None,
    }
}

/// Returns how many pictures of the pass went to `sender`
fn decoded(
    path: &Path,
    pass: Pass,
    sender: &SyncSender<Sent>,
    player: &Weak<()>,
) -> Result<usize, Stop> {
    let mut track = Track::open(path).map_err(Stop::Failed)?;
    let Some(Span {
        from,
        to,
        shows: first,
    }) = track.span(pass.from, pass.to)
    else {
        return Ok(0);
    };
    let (turn, colors) = (track.turn, track.colors);
    let send = |pictures: Vec<(f64, Decoded)>, sent: usize| {
        pictures
            .iter()
            .filter(|(shows, _)| (first..pass.to).contains(shows))
            .try_fold(sent, |sent, (shows, picture)| {
                let frame = Frame {
                    at: pass.at + (shows - pass.from).max(0.0),
                    picture: rgba(picture, colors).turned(turn),
                };
                sender
                    .send(Sent::Picture(frame))
                    .map(|()| sent + 1)
                    .map_err(|_| Stop::Gone)
            })
    };
    let mut decoder = primed(&track);
    let order = Order::new(track.samples[from..=to].iter().map(|sample| sample.shows));
    (from..=to)
        .try_fold((order, 0), |(order, sent), index| {
            if player.strong_count() == 0 {
                return Err(Stop::Gone);
            }
            let sample = track.sample(index).map_err(Stop::Failed)?;
            let units = track.units(&sample);
            // Parameter set in a sample, as avc3 allows, which the check of the
            // description at load cannot see
            within_levels(&units).map_err(Stop::Failed)?;
            let picture = picture(&mut decoder, &units);
            let (due, order) = order.decoded(index - from, picture);
            if order.waiting() > REORDER {
                return Err(Stop::Failed(UNDECODABLE.to_owned()));
            }
            Ok((order, send(due, sent)?))
        })
        .map(|(_, sent)| sent)
}

/// Returns a decoder that has taken in the parameter sets of `track`
fn primed(track: &Track) -> Decoder {
    let mut decoder = Decoder::new();
    // Parameter sets that fail to decode leave every sample to fail as well
    track.parameter_sets().iter().for_each(|unit| {
        let _ = decoder.decode_nal(unit);
    });
    decoder
}

/// Returns the finished picture that the NAL units of a sample decode to
/// with `decoder`, if it holds eight bits for each color, with the colors
/// shared by four pixels, as [`rgba`] needs
fn picture(decoder: &mut Decoder, units: &[NalUnit<'_>]) -> Option<Decoded> {
    // Unit that fails to decode adds nothing to the picture, which
    // decoding goes on without, and a sample that holds two pictures, as no
    // file should, keeps the second, which the decoder finishes last
    let earlier = units
        .iter()
        .filter_map(|unit| decoder.decode_nal(unit).ok().flatten())
        .last();
    decoder
        .flush()
        .or(earlier)
        .filter(|picture| picture.bit_depth == 8 && picture.chroma_format == ChromaFormat::Yuv420)
}
