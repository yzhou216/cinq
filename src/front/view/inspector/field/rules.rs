// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rules of a field: when it is ignored, whether it reads, and its hint

use super::Field;
use crate::back::{Advance, Cue, Destination, Kind, Medium, osc_packet};

impl Field {
    /// Returns why the cue ignores the value of this field, such as the
    /// post-wait of an auto-follow cue, or the post-wait and Then setting of a
    /// cue in a group, which goes on to no cue
    pub(super) fn ignored(self, cue: &Cue, inside: bool) -> Option<&'static str> {
        match self {
            Field::PostWait | Field::Then if inside => Some("in a group"),
            Field::PostWait if cue.advance == Advance::Follow => Some("with auto-follow"),
            Field::LoopStart | Field::LoopEnd if !cue.looping => Some("not looping"),
            _ => None,
        }
    }

    fn unreadable(self, cue: &Cue) -> bool {
        match self {
            Field::PreWait => !cue.pre_wait.is_valid(),
            Field::Duration => cue.kind.has_duration() && !cue.duration.is_valid(),
            Field::PostWait => !cue.post_wait.is_valid(),
            Field::Start => !cue.start.is_valid(),
            Field::End => !cue.end.is_valid(),
            Field::LoopStart => !cue.loop_start.is_valid(),
            Field::LoopEnd => !cue.loop_end.is_valid(),
            _ => false,
        }
    }

    /// Returns whether the text of the field reads as a value, which only
    /// a time, a destination, or a message can fail to
    pub(super) fn valid(self, cue: &Cue) -> bool {
        match self {
            Field::Target if cue.kind == Kind::Network => {
                Destination::parse(&cue.destination).is_some()
            }
            Field::Osc => osc_packet(&cue.message).is_some(),
            _ => !self.unreadable(cue),
        }
    }

    pub(super) fn placeholder(self, cue: &Cue) -> &'static str {
        match self {
            Field::Target => match cue.kind.medium() {
                Some(Medium::Sound) => "path of a sound file",
                Some(Medium::Video) => "path of a video file",
                Some(Medium::Picture) => "path of a picture file",
                None if cue.kind == Kind::Network => "host:port or udp://host:port",
                None => "",
            },
            Field::Osc => "/address arguments",
            Field::PreWait | Field::Duration | Field::PostWait | Field::Start => "0",
            Field::End => "end of file",
            Field::LoopStart => "start of cue",
            Field::LoopEnd => "end of cue",
            _ => "",
        }
    }
}

/// Returns the sentence that tells which of the time fields in `columns`
/// reads as no time, if one does, since such a time counts as zero, except
/// for an end or a loop time, which is then left empty.  A field that the
/// cue ignores, `inside` a group or not, is passed over, since the view shows
/// it greyed out.
pub(in super::super) fn unread(cue: &Cue, inside: bool, columns: &[&[Field]]) -> Option<String> {
    columns
        .iter()
        .copied()
        .flatten()
        .filter(|field| field.ignored(cue, inside).is_none())
        .find(|field| field.unreadable(cue))
        .map(|field| {
            let reading = match field {
                Field::End | Field::LoopStart | Field::LoopEnd => "reads as empty",
                _ => "counts as zero",
            };
            format!(
                "{} {reading}: use seconds or minutes:seconds",
                field.label(cue)
            )
        })
}
