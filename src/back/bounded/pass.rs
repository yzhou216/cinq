// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Passes over many questions to the file system on one helper thread
//!
//! A pass that asked each question on a thread of its own would start a
//! thread for each, again at every pass.  [`Claims::any`] asks them in order
//! on one helper thread, which tells only what the pass found, while the
//! asker watches the count of questions answered move on.  Where the count
//! stands still for the wait of one question, the asker leaves the helper to
//! that question, and a new helper goes on with the questions after it.  The
//! helper claims the key of each question while it asks it, so that no other
//! pass asks a question that hangs again until it answers.

use std::{
    ops::ControlFlow,
    sync::{
        Arc, Mutex,
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::Duration,
};

use super::{Claim, Claims};
use crate::lock::lock;

/// Question of a pass, which the helpers share
type Ask<T> = Arc<dyn Fn(&T) -> bool + Send + Sync>;

/// What the helper of a pass and its asker share
struct Progress {
    /// Count of the questions that the helper has answered
    answered: usize,
    /// Whether the asker has left the helper, which then ends once the
    /// question that holds it answers
    left: bool,
}

/// Helper thread that asks the questions of a pass from one on
struct Helper {
    /// Count of the questions of the pass
    count: usize,
    from: usize,
    progress: Arc<Mutex<Progress>>,
    found: mpsc::Receiver<bool>,
}

/// How a helper ended, as its asker saw it
enum Outcome {
    /// Whether a question of the pass held
    Found(bool),
    /// Place of the question that the helper did not answer
    Stopped(usize),
}

impl<K: Ord + Clone + Send + 'static> Claims<K> {
    /// Returns whether `ask` holds for one of `items`, asked in order on a
    /// helper thread named `name`, which stops at the first that it holds
    /// for.  An item whose key is claimed, as the key of one whose earlier
    /// ask has not answered is, counts as one that it does not hold for,
    /// with no wait.  An item that has not answered after `wait`, or twice
    /// `wait` at most, keeps its thread and the claim of its key, and a new
    /// thread goes on with the items after it, as one does after an ask that
    /// panics.  Where no thread can start, the items left count as ones that
    /// it does not hold for.
    pub(in crate::back) fn any<T: Send + Sync + 'static>(
        &'static self,
        items: &Arc<[T]>,
        key: fn(&T) -> &K,
        wait: Duration,
        name: &str,
        ask: impl Fn(&T) -> bool + Send + Sync + 'static,
    ) -> bool {
        let ask: Ask<T> = Arc::new(ask);
        let mut from = 0;
        while from < items.len() {
            let Some(helper) = self.helper(items, key, from, name, &ask) else {
                return false;
            };
            match helper.outcome(wait) {
                Outcome::Found(found) => return found,
                Outcome::Stopped(at) => from = at + 1,
            }
        }
        false
    }

    /// Returns the helper that asks about `items` from the one at `from` on,
    /// or none when no thread can start
    fn helper<T: Send + Sync + 'static>(
        &'static self,
        items: &Arc<[T]>,
        key: fn(&T) -> &K,
        from: usize,
        name: &str,
        ask: &Ask<T>,
    ) -> Option<Helper> {
        let progress = Arc::new(Mutex::new(Progress {
            answered: 0,
            left: false,
        }));
        let (sender, found) = mpsc::channel();
        let (shared, asked, ask) = (Arc::clone(&progress), Arc::clone(items), Arc::clone(ask));
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                // Answers go out under the lock, which the asker takes to
                // leave, so that it never leaves a helper that has answered
                let told = asked[from..].iter().try_for_each(|item| {
                    // Claim given back as soon as the question answers, or
                    // panics
                    let holds = Claim::of(self, key(item).clone()).is_some_and(|_claim| ask(item));
                    let mut progress = lock(&shared);
                    if progress.left {
                        ControlFlow::Break(())
                    } else if holds {
                        let _ = sender.send(true);
                        ControlFlow::Break(())
                    } else {
                        progress.answered += 1;
                        ControlFlow::Continue(())
                    }
                });
                if told.is_continue() {
                    let _ = sender.send(false);
                }
            })
            .ok()?;
        Some(Helper {
            count: items.len(),
            from,
            progress,
            found,
        })
    }
}

impl Helper {
    /// Returns what the helper found, or where it stopped: at a question
    /// that panicked, or at one during which the count of questions
    /// answered stood still from one `wait` to the next, which takes from
    /// `wait` to twice `wait`, whose key the helper still claims
    fn outcome(self, wait: Duration) -> Outcome {
        let mut seen = 0;
        loop {
            match self.found.recv_timeout(wait) {
                Ok(found) => return Outcome::Found(found),
                Err(RecvTimeoutError::Disconnected) => {
                    return Outcome::Stopped(self.from + lock(&self.progress).answered);
                }
                Err(RecvTimeoutError::Timeout) => {
                    let mut progress = lock(&self.progress);
                    if let Ok(found) = self.found.try_recv() {
                        return Outcome::Found(found);
                    }
                    let at = self.from + progress.answered;
                    // Helper past the last question is about to answer
                    if progress.answered == seen && at < self.count {
                        progress.left = true;
                        return Outcome::Stopped(at);
                    }
                    seen = progress.answered;
                }
            }
        }
    }
}
