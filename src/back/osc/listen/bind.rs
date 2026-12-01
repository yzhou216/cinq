// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Binding of the UDP socket, with the tries again and the words about a
//! failure

use std::{
    io,
    net::{SocketAddr, UdpSocket},
    thread,
    time::Duration,
};

use futures::channel::mpsc;

use super::{Heard, LOOK, reason, tell};
use crate::warn;

/// Returns the socket on `address`, trying again every [`RETRY`] while the
/// stream lasts, so that a port that another program frees later comes into
/// use without a change of the file.  The first failure is tried again after
/// [`RELEASE`] and not told, since the thread of the setting before may still
/// hold the port, as it does when the setting moves between two addresses of
/// one port.  A later failure is told once, and so is the success that
/// follows it.
pub(super) fn bound(
    address: SocketAddr,
    sender: &mpsc::UnboundedSender<Heard>,
    release: Duration,
    retry: Duration,
) -> Option<UdpSocket> {
    let bind = || {
        UdpSocket::bind(address).and_then(|socket| {
            socket.set_read_timeout(Some(LOOK))?;
            Ok(socket)
        })
    };
    let mut failures = 0_u32;
    while !sender.is_closed() {
        match bind() {
            Ok(socket) => {
                if failures > 1 {
                    tell(sender, Heard::Listening);
                }
                return Some(socket);
            }
            Err(error) => {
                failures += 1;
                complain(address, &error, failures, retry, sender);
                thread::sleep(if failures == 1 { release } else { retry });
            }
        }
    }
    None
}

/// Tells of the failure to bind on `address` that is the `failures`th in a
/// row: standard error hears of every one after the first, and the sidebar
/// of the second
fn complain(
    address: SocketAddr,
    error: &io::Error,
    failures: u32,
    retry: Duration,
    sender: &mpsc::UnboundedSender<Heard>,
) {
    if failures > 1 {
        warn::once(&format!(
            "osc_listen: cannot listen on {address}: {error}; trying again every {} seconds",
            retry.as_secs()
        ));
    }
    if failures == 2 {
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
