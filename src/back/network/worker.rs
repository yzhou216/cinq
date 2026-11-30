// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Workers of the destinations of network cues, which deliver their messages
//! in order

use std::{
    io,
    net::{SocketAddr, TcpStream},
    sync::{atomic::Ordering, mpsc},
    time::Instant,
};

use super::{Shared, address::udp_socket, connection, patience::Patience};
use crate::{
    back::osc::{self, Destination, Outgoing},
    lock::lock,
    survive, warn,
};

/// What a worker keeps of its destination, with when it last took a message
pub(super) type Kept = (Instant, Link);

/// Open TCP connection of a destination, or the address that the host name
/// of a UDP destination resolved to, which a burst of datagrams then looks
/// up once instead of once each, since a name such as one ending in `.local`
/// can take longer to resolve than the messages may wait
pub(super) enum Link {
    Tcp(TcpStream),
    Udp(SocketAddr),
}

/// Delivers the messages to `destination` in order until its queue ends,
/// which closes the connection, with `resolve` finding the address of a UDP
/// host.  A message whose delivery panics fails like one that cannot be
/// sent, and the worker goes on to the next.
pub(super) fn work(
    destination: &str,
    messages: &mpsc::Receiver<(Instant, Outgoing)>,
    shared: &Shared,
    patience: Patience,
    resolve: fn(&str) -> io::Result<SocketAddr>,
) {
    messages.iter().fold(None, |kept, (handed, outgoing)| {
        // Burst ends after a quiet second, whenever the dispatcher notices
        let fresh = kept.filter(|(used, _): &Kept| used.elapsed() <= patience.quiet);
        let delivered = survive::survived("network output", || {
            deliver(fresh, outgoing, handed, patience, resolve)
        })
        .unwrap_or_else(|reason| Err(io::Error::other(format!("internal error: {reason}"))));
        let kept = match delivered {
            Ok(kept) => {
                drop(lock(&shared.problems).remove(destination));
                kept
            }
            Err(error) => {
                warn::once(&format!("network cue to {destination}: {error}"));
                lock(&shared.problems).insert(destination.to_owned(), warn::words(&error));
                None
            }
        };
        shared.pending.fetch_sub(1, Ordering::Relaxed);
        kept
    });
}

/// Returns what the worker keeps of the destination after the message, if
/// anything, with `resolve` finding the address of a UDP host that it does
/// not keep
pub(super) fn deliver(
    kept: Option<Kept>,
    Outgoing {
        destination,
        packet,
    }: Outgoing,
    handed: Instant,
    patience: Patience,
    resolve: impl FnOnce(&str) -> io::Result<SocketAddr>,
) -> io::Result<Option<Kept>> {
    let link = kept.map(|(_, link)| link);
    match destination {
        Destination::Udp(address) => {
            patience.left(handed)?;
            let to = match link {
                Some(Link::Udp(to)) => to,
                _ => resolve(&address)?,
            };
            // Finding the host may have taken the rest of the time
            patience.left(handed)?;
            udp_socket()?.send_to(&packet, to)?;
            Ok(Some((Instant::now(), Link::Udp(to))))
        }
        Destination::Tcp(address) => {
            let stream = link.and_then(|link| match link {
                Link::Tcp(stream) => Some(stream),
                Link::Udp(_) => None,
            });
            connection::written(stream, &address, &osc::framed(&packet), handed, patience)
                .map(|stream| Some((Instant::now(), Link::Tcp(stream))))
        }
    }
}
