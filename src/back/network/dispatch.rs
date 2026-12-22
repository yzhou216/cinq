// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Dispatch of the messages of network cues to the workers of their
//! destinations

use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::Instant,
};

use super::{Shared, address::ipv4_address, patience::Patience, worker::work};
use crate::{
    back::osc::{Destination, Outgoing},
    survive::{self, Worker},
};

/// Queue into the worker of one destination, with each message as handed
/// over
pub(super) type Queue = mpsc::Sender<(Instant, Outgoing)>;

/// Hands each message to the worker of its destination, which it starts at
/// the first message, so that a destination that does not answer cannot
/// delay the others.  A worker whose destination has been quiet for
/// [`Patience::quiet`] is let go: it delivers what is queued, ends, and
/// closes its connection.
pub(super) fn dispatch(
    messages: &mpsc::Receiver<Vec<(Instant, Outgoing)>>,
    shared: &Arc<Shared>,
    patience: Patience,
) {
    // Each worker's queue by destination, with when it last took a message
    let mut workers = BTreeMap::<Destination, (Instant, Queue)>::new();
    loop {
        // Without a worker to let go, only a message needs a wake
        let received = if workers.is_empty() {
            messages.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            messages.recv_timeout(patience.quiet)
        };
        let batch = match received {
            Ok(batch) => batch,
            Err(RecvTimeoutError::Timeout) => Vec::new(),
            Err(RecvTimeoutError::Disconnected) => return,
        };
        for (handed, outgoing) in batch {
            // Starting a worker can panic, as it fails where the system has
            // no thread to give, and then nothing takes the count back
            let prepared = survive::survived(Worker::NetworkDispatch, || {
                let destination = outgoing.destination.clone();
                let queue = workers.remove(&destination).map_or_else(
                    || started(&destination, shared, patience),
                    |(_, queue)| queue,
                );
                (destination, queue)
            });
            match prepared {
                Ok((destination, queue)) => {
                    hand(&queue, (handed, outgoing), shared);
                    workers.insert(destination, (Instant::now(), queue));
                }
                // The panic went to standard error through `survived`
                Err(_) => {
                    shared.pending.done(1);
                }
            }
        }
        workers.retain(|_, (used, _)| used.elapsed() <= patience.quiet);
    }
}

/// Gives the worker its message, or takes the count of it back where the
/// worker has gone, which only a panic outside a delivery causes, since
/// nothing else would
pub(super) fn hand(queue: &Queue, message: (Instant, Outgoing), shared: &Shared) {
    if queue.send(message).is_err() {
        shared.pending.done(1);
    }
}

fn started(destination: &Destination, shared: &Arc<Shared>, patience: Patience) -> Queue {
    let (queue, messages) = mpsc::channel();
    let destination = destination.clone();
    let shared = Arc::clone(shared);
    thread::spawn(move || work(&destination, &messages, &shared, patience, ipv4_address));
    queue
}
