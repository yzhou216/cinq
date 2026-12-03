// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Naming, targeting, and timing rules of a cue

use std::{ffi::OsStr, path::Path};

use super::{Advance, Cue, CueId, Edit, Groups, Kind, seconds::sum};

impl Cue {
    pub(super) fn new_name(kind: Kind) -> String {
        format!("New {kind} cue")
    }

    /// Returns the edit that makes the cue play or show `file`, which names
    /// the cue after the file as well while the cue goes by the name it was
    /// added with, or by the name of the file it had before, as QLab names
    /// the cues of files.  A path without a name for the cue, such as an
    /// emptied field, gives back the name the cue was added with, and the
    /// name follows the path again once a path is typed anew.
    pub fn playing(&self, file: String) -> Edit {
        let added = Self::new_name(self.kind);
        let unnamed = self.name == added || Some(self.name.as_str()) == stem(&self.file);
        match (stem(&file), unnamed) {
            (Some(name), true) => Edit::FileAndName {
                name: name.to_owned(),
                file,
            },
            (None, true) => Edit::FileAndName { name: added, file },
            (_, false) => Edit::File(file),
        }
    }

    /// Returns the file that the cue names, without the spaces around it,
    /// which do not count, so that a pasted path with a trailing newline
    /// still loads; or none when the cue names no file
    pub fn file_name(&self) -> Option<&str> {
        Some(self.file.trim()).filter(|name| !name.is_empty())
    }

    /// Returns the length of the cue's action, which for an audio or video
    /// cue is its clip from start to end, without going round its loop.  It
    /// is zero for instant cues, for audio and video cues without a clip to
    /// play, and for picture cues, whose action has no end.
    pub fn action(&self) -> f32 {
        match self.kind {
            kind if kind.plays_file() => self.clip().map_or(0.0, |clip| clip.length() as f32),
            kind if kind.has_duration() => self.duration.value(),
            _ => 0.0,
        }
    }

    /// Returns whether the action of the cue has no end, which a cue that
    /// cannot play never has, since GO skips it
    pub(super) fn endless(&self) -> bool {
        (self.kind == Kind::Picture || self.loops()) && self.file_problem().is_none()
    }

    pub fn can_target(&self, other: &Cue) -> bool {
        other.id != self.id
            && match self.kind {
                Kind::Fade => other.kind.has_file(),
                Kind::Devamp => other.kind.plays_file(),
                kind => kind.has_target(),
            }
    }

    /// Returns the delay between this cue firing and it firing the next cue
    /// of the list of `groups`, or `None` when the next cue waits for GO
    pub(super) fn next_delay_in<'t>(
        &self,
        groups: &Groups,
        find: &dyn Fn(CueId) -> Option<&'t Cue>,
    ) -> Option<f32> {
        match self.advance {
            Advance::Manual => None,
            Advance::Continue => Some(sum(self.pre_wait.value(), self.post_wait.value())),
            Advance::Follow if groups.endless(self) => None,
            Advance::Follow => Some(sum(self.pre_wait.value(), groups.action_of(self, find))),
        }
    }
}

fn stem(file: &str) -> Option<&str> {
    Path::new(file.trim()).file_stem().and_then(OsStr::to_str)
}
