// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Packets of one round, which go out on every interface

use std::{io, net::UdpSocket, time::Instant};

use uuid::Uuid;

use super::super::{Interface, Universe, Universes, artnet, leaving::Leaving, sacn};
use crate::back::patch::DARK;

/// How each send of a round went
pub(super) type Sends = Vec<io::Result<usize>>;

pub(super) struct Frame<'a> {
    pub(super) socket: &'a UdpSocket,
    pub(super) interfaces: &'a [Interface],
    pub(super) cid: Uuid,
    pub(super) sequence: u8,
}

impl Frame<'_> {
    /// Sends the packets of a universe on every interface and returns how
    /// each send went
    fn everywhere(&self, universe: u16, artnet: Option<&[u8]>, sacn: &[u8]) -> Sends {
        self.interfaces
            .iter()
            .flat_map(|interface| interface.send(self.socket, universe, artnet, sacn))
            .collect()
    }

    /// Sends the levels of `channels` as Art-Net and as sACN, which ends
    /// the stream of the universe when `terminated`
    fn levels(&self, universe: u16, channels: &Universe, terminated: bool) -> Sends {
        self.everywhere(
            universe,
            artnet::packet(universe, channels).as_deref(),
            &sacn::packet(self.cid, universe, self.sequence, channels, terminated),
        )
    }

    pub(super) fn steady(&self, latest: &Universes) -> Sends {
        latest
            .iter()
            .flat_map(|(&universe, channels)| self.levels(universe, channels, false))
            .collect()
    }

    pub(super) fn ending(&self, leaving: &Leaving) -> Sends {
        leaving
            .frame()
            .flat_map(|(universe, terminated)| self.levels(universe, &DARK, terminated))
            .collect()
    }

    /// Sends the list of universes when the patch has some and the last
    /// list is old, and returns how each send went with the time of the
    /// last list
    pub(super) fn listed(
        &self,
        latest: &Universes,
        announced: Option<Instant>,
    ) -> (Sends, Option<Instant>) {
        if !latest.is_empty() && announced.is_none_or(|at| at.elapsed() >= sacn::DISCOVERY_INTERVAL)
        {
            let universes: Vec<u16> = latest.keys().copied().collect();
            let announced = Some(Instant::now());
            let sends = sacn::discovery(self.cid, &universes)
                .iter()
                .flat_map(|page| self.everywhere(sacn::DISCOVERY, None, page))
                .collect();
            (sends, announced)
        } else {
            (Vec::new(), announced)
        }
    }
}
