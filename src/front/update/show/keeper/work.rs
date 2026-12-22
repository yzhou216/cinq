// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Thread of the keeper, which makes the changes that come to it in order

use std::{iter, sync::mpsc};

use itertools::{Either, Itertools};

use super::{
    change::{Change, Job},
    drafts::Waiting,
};
use crate::survive::{self, Worker};

/// Each turn takes every job that waits, makes only the newest change to
/// each file, in the order of those changes, and then runs what is to run
/// after them
pub(super) fn work(
    jobs: &mpsc::Receiver<Job>,
    outcomes: &mpsc::Sender<Result<(), String>>,
    waiting: &Waiting,
) {
    jobs.iter().for_each(|first| {
        let (changes, afters): (Vec<_>, Vec<_>) = iter::once(first)
            .chain(jobs.try_iter())
            .partition_map(|job| match job {
                Job::Change(change) => Either::Left(change),
                Job::After(then) => Either::Right(then),
            });
        let newest: Vec<Change> = changes
            .into_iter()
            .rev()
            .unique_by(|change| change.file().to_owned())
            .collect();
        newest
            .into_iter()
            .rev()
            .map(|change| change.made(waiting))
            .for_each(|outcome| {
                // Keeper has gone, and with it the one who wants the news
                let _ = outcomes.send(outcome);
            });
        // A job that panics leaves the later ones to run, and whoever waits
        // on its answer finds the way to it closed
        afters.into_iter().for_each(|then| {
            let _ = survive::survived(Worker::UnsavedChanges, then);
        });
    });
}
