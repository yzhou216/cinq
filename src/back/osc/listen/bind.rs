// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Binding of the UDP socket, with the tries again and the words about a
//! failure

use std::{
    io, iter,
    net::{SocketAddr, UdpSocket},
    thread,
    time::Duration,
};

use futures::channel::mpsc;

use super::{Heard, LOOK, reason, tell};
use crate::warn;

/// Where a try to bind stands in the tries on one address, which tell what
/// its failure says and how long to wait before the next
#[derive(Clone, Copy, PartialEq, Eq)]
enum Attempt {
    /// Nothing has failed yet.  A failure is not told, and is tried again
    /// after `release`, since the thread of the setting before may still
    /// hold the port, as it does when the setting moves between two
    /// addresses of one port.
    First,
    /// One failure came before.  This one goes to standard error and to the
    /// sidebar.
    Second,
    /// Two or more came before.  A failure goes to standard error only, and
    /// a success tells the sidebar that the failure is over.
    Later,
}

impl Attempt {
    /// Returns every try in order, without end
    fn all() -> impl Iterator<Item = Self> {
        [Self::First, Self::Second]
            .into_iter()
            .chain(iter::repeat(Self::Later))
    }

    fn wait(self, release: Duration, retry: Duration) -> Duration {
        match self {
            Self::First => release,
            Self::Second | Self::Later => retry,
        }
    }
}

/// Returns the socket on `address`, trying again every `retry` while the
/// stream lasts, so that a port that another program frees later comes into
/// use without a change of the file.  The first failure is tried again after
/// `release` and not told, as [`Attempt::First`] says.  A later failure is
/// told once, and so is the success that follows it.
pub(super) fn bound(
    address: SocketAddr,
    sender: &mpsc::UnboundedSender<Heard>,
    release: Duration,
    retry: Duration,
) -> Option<UdpSocket> {
    Attempt::all()
        .take_while(|_| !sender.is_closed())
        .find_map(|attempt| match bind(address) {
            Ok(socket) => {
                if attempt == Attempt::Later {
                    tell(sender, Heard::Listening);
                }
                Some(socket)
            }
            Err(error) => {
                complain(address, &error, attempt, retry, sender);
                thread::sleep(attempt.wait(release, retry));
                None
            }
        })
}

fn bind(address: SocketAddr) -> io::Result<UdpSocket> {
    UdpSocket::bind(address).and_then(|socket| {
        socket.set_read_timeout(Some(LOOK))?;
        Ok(socket)
    })
}

/// Tells of the failure of `attempt` to bind on `address`: standard error
/// hears of every one after the first, and the sidebar of the second
fn complain(
    address: SocketAddr,
    error: &io::Error,
    attempt: Attempt,
    retry: Duration,
    sender: &mpsc::UnboundedSender<Heard>,
) {
    if attempt != Attempt::First {
        warn::once(&format!(
            "osc_listen: cannot listen on {address}: {error}; trying again every {} seconds",
            retry.as_secs()
        ));
    }
    if attempt == Attempt::Second {
        // The sidebar is narrow and its warnings lie below the lists, so
        // that the line leaves out the address, which the file holds, and
        // words the reason by the kind of the error, without the system's
        // text
        tell(
            sender,
            Heard::Failed(format!(
                "osc_listen: cannot listen, {}; retrying",
                reason(error)
            )),
        );
    }
}
