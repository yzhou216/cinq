// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Workers of the destinations of network cues, which deliver their messages
//! in order

use std::{
    io,
    net::{SocketAddr, TcpStream},
    sync::mpsc::{self, RecvTimeoutError},
    time::Instant,
};

use super::{Shared, address::udp_socket, connection, patience::Patience};
use crate::{
    back::osc::{self, Destination, Outgoing},
    lock::lock,
    survive::{self, Worker},
    warn,
};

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
/// host.  A burst ends when no message comes for [`Patience::quiet`], and
/// the link goes with it, or when a message was handed over after that
/// long a quiet since the link was last used.  A message whose delivery
/// panics fails like one that cannot be sent, and the worker goes on to the
/// next.
pub(super) fn work(
    destination: &Destination,
    messages: &mpsc::Receiver<(Instant, Outgoing)>,
    shared: &Shared,
    patience: Patience,
    resolve: impl Fn(&str) -> io::Result<SocketAddr>,
) {
    std::iter::repeat_with(|| messages.recv_timeout(patience.quiet))
        .map_while(|received| match received {
            Ok(message) => Some(Some(message)),
            Err(RecvTimeoutError::Timeout) => Some(None),
            Err(RecvTimeoutError::Disconnected) => None,
        })
        .fold(None, |kept: Option<(Instant, Link)>, message| {
            // Nothing came within the quiet spell, which ends the burst
            let (handed, outgoing) = message?;
            // A wait that ended late on a busy machine cannot hide a quiet spell,
            // since the message is judged by its own time
            let link = kept
                .filter(|(used, _)| !patience.outlasted(*used, handed))
                .map(|(_, link)| link);
            let delivered = survive::survived(Worker::NetworkOutput, || {
                deliver(link, outgoing, handed, patience, &resolve)
            })
            .unwrap_or_else(|reason| Err(io::Error::other(format!("internal error: {reason}"))));
            let kept = noted(shared, destination, delivered).map(|link| (Instant::now(), link));
            shared.pending.done(1);
            kept
        });
}

/// Records in `shared` how the delivery to `destination` ended, with its
/// problem told to standard error once, and returns the link that the
/// worker keeps, which a failure takes away
fn noted(shared: &Shared, destination: &Destination, delivered: io::Result<Link>) -> Option<Link> {
    match delivered {
        Ok(link) => {
            drop(lock(&shared.problems).remove(destination));
            Some(link)
        }
        Err(error) => {
            warn::once(&format!("network cue to {destination}: {error}"));
            lock(&shared.problems).insert(destination.clone(), warn::words(&error));
            None
        }
    }
}

/// Returns what the worker keeps of the destination after the message, with
/// `resolve` finding the address of a UDP host that it does not keep
pub(super) fn deliver(
    link: Option<Link>,
    Outgoing {
        destination,
        packet,
    }: Outgoing,
    handed: Instant,
    patience: Patience,
    resolve: impl FnOnce(&str) -> io::Result<SocketAddr>,
) -> io::Result<Link> {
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
            Ok(Link::Udp(to))
        }
        Destination::Tcp(address) => {
            let stream = link.and_then(|link| match link {
                Link::Tcp(stream) => Some(stream),
                Link::Udp(_) => None,
            });
            connection::written(stream, &address, &osc::framed(&packet), handed, patience)
                .map(Link::Tcp)
        }
    }
}
