// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Destination of a network cue, read from the text that the operator writes

use std::{fmt, net::Ipv4Addr};

/// Characters that no host holds, of the names and IPv4 addresses that are
/// taken: those of an IPv6 literal, of a URL, and of a second port, and the
/// null that the resolver rejects
const NOT_IN_HOST: [char; 5] = [':', '[', ']', '/', '\0'];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Destination {
    Tcp(String),
    Udp(String),
}

/// Writes the destination with its scheme, as `tcp://host:port` or
/// `udp://host:port`, so that the two read alike and name the worker of the
/// destination
impl fmt::Display for Destination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tcp(address) => write!(f, "tcp://{address}"),
            Self::Udp(address) => write!(f, "udp://{address}"),
        }
    }
}

impl Destination {
    /// Reads `host:port`, with or without a `tcp://` before it, or
    /// `udp://host:port`, and returns none for text of any other form, as for
    /// a host that holds a colon, a bracket, or a slash, which no lookup of
    /// an IPv4 address could resolve
    pub fn parse(text: &str) -> Option<Self> {
        let (destination, address) = Self::split(text);
        let (host, port) = address.rsplit_once(':')?;
        (Self::host_is_valid(host) && Self::port_is_valid(port))
            .then(|| destination(address.to_owned()))
    }

    /// Returns whether `text` reads as `host:port` with a good host but a
    /// port that is not a number from 1 to 65535
    pub(in crate::back) fn port_is_bad(text: &str) -> bool {
        Self::split(text)
            .1
            .rsplit_once(':')
            .is_some_and(|(host, port)| Self::host_is_valid(host) && !Self::port_is_valid(port))
    }

    fn split(text: &str) -> (fn(String) -> Self, &str) {
        let text = text.trim();
        match text.strip_prefix("udp://") {
            Some(address) => (Self::Udp, address),
            None => (Self::Tcp, text.strip_prefix("tcp://").unwrap_or(text)),
        }
    }

    /// Holds a name or an IPv4 address.  A host of digits and dots must read
    /// as an address in full, since the system resolver also takes a zero
    /// before an octet for octal and fewer than four octets for a short
    /// form, and would send to a machine other than the one that is written.
    fn host_is_valid(host: &str) -> bool {
        !host.is_empty()
            && !host.contains(char::is_whitespace)
            && !host.contains(NOT_IN_HOST)
            && (!reads_as_number(host) || host.parse::<Ipv4Addr>().is_ok())
    }

    pub fn port_is_valid(port: &str) -> bool {
        port.parse::<u16>().is_ok_and(|port| port > 0)
    }
}

/// Returns whether the system resolver reads `host` as an address, as it
/// does a host of digits and dots, one whose last label is a number, or one
/// whose last label starts with `0x`, reading a leading zero as octal and
/// `0x` as hexadecimal
fn reads_as_number(host: &str) -> bool {
    let last = host.rsplit('.').next().unwrap_or(host);
    host.chars().all(|c| c.is_ascii_digit() || c == '.')
        || (!last.is_empty() && last.chars().all(|c| c.is_ascii_digit()))
        || last
            .get(..2)
            .is_some_and(|start| start.eq_ignore_ascii_case("0x"))
}
