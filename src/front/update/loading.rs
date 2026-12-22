// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Loading the files of audio, video, and picture cues, and looking again
//! at those that have been read, for a file that has changed or gone, or
//! that has come back
//!
//! Reading a file can block for a long time when its drive is slow or has
//! gone, so the files are read on threads of their own, and what each file
//! holds comes back as soon as it is read, so that a slow file holds back
//! only its own cues.  One load and one recheck run at a time, so that a
//! read that hangs piles up no reads behind it, and a recheck that hangs
//! never holds back a file just named.  Opening another show ends both,
//! as what they read is for the show that went.  A recheck reads only the
//! files whose stamps have changed, as [`load_each`] tells, and the
//! subscription wakes it only when [`watch`](crate::back::watch) finds a
//! file that differs from what its cue read.

use iced::Task;

use super::{ShowId, streamed_from_own_thread};
use crate::{
    back::{Command, Found, Load, load_each},
    front::{App, Message, Report},
};

impl App {
    pub(super) fn load(self) -> (Self, Task<Message>) {
        let loads = Load::all(&self.workspace, self.workspace.unloaded());
        if self.loading || loads.is_empty() {
            return (self, Task::none());
        }
        Self {
            loading: true,
            ..self
        }
        .with_task(|app| {
            read(loads, app.show.id(), |show, found| {
                Message::Report(Report::Loaded(show, found))
            })
        })
    }

    pub(super) fn loaded(self, show: ShowId, found: Option<Vec<Found>>) -> Self {
        match found {
            Some(found) => self.with_found(show, found),
            None if show == self.show.id() => Self {
                loading: false,
                ..self
            },
            None => self,
        }
    }

    pub(super) fn recheck(self) -> (Self, Task<Message>) {
        let loads = Load::all(&self.workspace, self.workspace.to_recheck());
        if self.rechecking || loads.is_empty() {
            return (self, Task::none());
        }
        Self {
            rechecking: true,
            ..self
        }
        .with_task(|app| {
            read(loads, app.show.id(), |show, found| {
                Message::Report(Report::Rechecked(show, found))
            })
        })
    }

    /// Returns the state with the files that cues have read kept up to
    /// date, which lists them anew only when the show has changed them
    pub(super) fn rewatched(self) -> Self {
        let watched = self.watched.of(&self.workspace, self.show.id());
        Self { watched, ..self }
    }

    pub(super) fn rechecked(self, show: ShowId, found: Option<Vec<Found>>) -> Self {
        match found {
            Some(found) => self.with_found(show, found),
            None if show == self.show.id() => Self {
                rechecking: false,
                ..self
            },
            None => self,
        }
    }

    /// Records what reading the files of the show of identity `show`
    /// found, as one command, unless another show has taken its place since
    fn with_found(self, show: ShowId, found: Vec<Found>) -> Self {
        if show == self.show.id() {
            self.send(Command::Loaded(found))
        } else {
            self
        }
    }
}

/// Returns the task that reads the files of `loads` and tells what it finds,
/// in one message for every file read by the time the interface takes it,
/// then, with nothing found, that every file is done
fn read(
    loads: Vec<Load>,
    show: ShowId,
    done: fn(ShowId, Option<Vec<Found>>) -> Message,
) -> Task<Message> {
    streamed_from_own_thread(move |sender| load_each(loads, sender))
        .map(move |found| done(show, Some(found.into_iter().flatten().collect())))
        .chain(Task::done(done(show, None)))
}
