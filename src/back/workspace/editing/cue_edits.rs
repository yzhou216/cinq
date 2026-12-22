// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Edits to one cue, and what loading its file found

use super::super::{
    Workspace,
    history::{Change, Unfollowed},
};
use crate::back::{CueId, Edit, Found, IdMap, Kind, Media, Stamp};

impl Workspace {
    /// Edits a cue and records the edit, unless it leaves the setting as it
    /// was, when it changes nothing at all.  Text fields send their text
    /// again on keys that change nothing, such as Backspace at the start of
    /// a field, and such an edit must not stop a running cue.
    pub(in crate::back::workspace) fn edited(self, id: CueId, edit: Edit) -> Self {
        let undo = self
            .cue(id)
            .map(|cue| cue.reverting(&edit))
            .filter(|undo| *undo != edit);
        match undo {
            Some(undo) => {
                let unfollowed = self.unfollowed(id, &edit);
                self.changed(id, edit.clone()).recorded(Change::Edited {
                    cue: id,
                    undo,
                    redo: edit,
                    unfollowed,
                })
            }
            None => self,
        }
    }

    /// Returns the dB of the change that `edit` makes to the level of cue
    /// `id` which its running cue does not follow, with the run that did not
    fn unfollowed(&self, id: CueId, edit: &Edit) -> Option<Unfollowed> {
        match (edit, self.cue(id)) {
            (Edit::Level(level), Some(cue)) if cue.kind.plays_file() => {
                self.active_of(id).map(|active| Unfollowed {
                    run: active.run,
                    by: active.unfollowed(level - cue.level),
                })
            }
            _ => None,
        }
    }

    /// Edits a cue without recording the edit, as undo and redo edit it.
    /// A running cue stops when it gets another file, which has yet to
    /// load, while a file name that leads to the same file, such as the
    /// one chosen again, leaves it playing.  A running audio or video cue
    /// moves its level by the change in the level of its cue, so that a cue
    /// that a fade has lowered stays lower, and a fade under way that leaves
    /// it playing goes on from there to its own level.  A cue that a panic
    /// or a fade is stopping keeps fading out, so that no edit brings it
    /// back.  The level of a fade cue is the level of the fades that the cue
    /// is making, which turn from where they are toward it in the time they
    /// have left, and of its runs that have yet to act.
    pub(in crate::back::workspace) fn changed(self, id: CueId, edit: Edit) -> Self {
        self.changed_by(id, edit, None)
    }

    /// Edits a cue as [`changed`](Self::changed) does, except that the run
    /// that `unfollowed` names moves by the change in the level of its cue
    /// less the part that it did not follow, which is how undo and redo
    /// take back or make again only what the run followed
    pub(in crate::back::workspace) fn changed_by(
        self,
        id: CueId,
        edit: Edit,
        unfollowed: Option<Unfollowed>,
    ) -> Self {
        let Some(cue) = self.cue(id) else {
            return self;
        };
        let (path, plays) = (self.path(cue), cue.kind.plays_file());
        let workspace = match edit {
            Edit::Level(level) if plays => {
                let by = level - cue.level;
                self.with_active(id, |active| match active.fade {
                    Some(fade) if fade.then_stop => active,
                    _ => active.moved(by + Unfollowed::slack(unfollowed, active.run)),
                })
            }
            Edit::Level(level) if cue.kind == Kind::Fade => {
                self.with_each_active(|active| active.retargeted(id, level))
            }
            _ => self,
        }
        .with_list_of(id, |cues| cues.edited(id, edit));
        let refiled = workspace
            .cue(id)
            .is_some_and(|cue| workspace.path(cue) != path);
        if refiled {
            workspace.stopped(id).with_media(id, Media::Unloaded, None)
        } else {
            workspace
        }
    }

    /// Records what loading the files of cues found, except for a cue that
    /// has been given another file since loading began, in one pass over
    /// the cues however many files were read.  A run whose sound could not
    /// start then ends, and the rest of its chain plays on, as GO skips a
    /// cue that cannot play.  Of two findings for one cue the later stands,
    /// as it would if each came on its own.
    pub(in crate::back::workspace) fn loaded(self, found: Vec<Found>) -> Self {
        let current: Vec<Found> = {
            let cues = self.cues_of(found.iter().map(|found| found.cue));
            found
                .into_iter()
                .filter(|found| {
                    cues.get(&found.cue)
                        .is_some_and(|cue| cue.file == found.file)
                })
                .collect()
        };
        let failed: Vec<CueId> = current
            .iter()
            .filter(|found| matches!(found.media, Media::Failed(_)))
            .map(|found| found.cue)
            .collect();
        let by_cue: IdMap<Found> = current
            .into_iter()
            .map(|found| (found.cue, found))
            .collect();
        let reads = if by_cue.is_empty() {
            self.reads
        } else {
            self.reads.wrapping_add(1)
        };
        let workspace = failed.into_iter().fold(self, Self::skipped);
        Self {
            lists: workspace
                .lists
                .into_iter()
                .map(|list| list.with_found(&by_cue))
                .collect(),
            reads,
            ..workspace
        }
    }

    /// Returns the workspace with what cue `id` holds of its file replaced,
    /// which the count of reads tells
    fn with_media(self, id: CueId, media: Media, seen: Option<Stamp>) -> Self {
        Self {
            reads: self.reads.wrapping_add(1),
            ..self
        }
        .with_list_of(id, |cues| cues.loaded(id, media, seen))
    }
}
