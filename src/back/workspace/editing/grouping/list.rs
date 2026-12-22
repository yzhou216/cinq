// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Order and depth of the cues of a list, and the moves of whole blocks of
//! cues that regrouping makes

use std::collections::HashMap;

use itertools::Itertools;

use crate::back::{Cue, CueId, CueList, Kind};

impl CueList {
    /// Returns the order of the cues, each with the depth that it keeps
    pub(in crate::back::workspace) fn arrangement(&self) -> Vec<(CueId, u8)> {
        self.cues.iter().map(|cue| (cue.id, cue.depth)).collect()
    }

    /// Returns the list with the cues of its rows from `at` on, as many as
    /// `arrangement` holds, in the order and at the depths of
    /// `arrangement`, and those of the rows that it leaves out after them.
    /// The other rows stay as they are.
    pub(super) fn arranged(self, at: usize, arrangement: &[(CueId, u8)]) -> Self {
        let places: HashMap<CueId, (usize, u8)> = arrangement
            .iter()
            .enumerate()
            .map(|(place, &(id, depth))| (id, (place, depth)))
            .collect();
        let end = at.saturating_add(arrangement.len()).min(self.cues.len());
        let mut cues = self.cues;
        let rows = &mut cues[at.min(end)..end];
        rows.sort_by_key(|cue| places.get(&cue.id).map_or(usize::MAX, |&(place, _)| place));
        rows.iter_mut()
            .filter_map(|cue| Some((places.get(&cue.id)?, cue)))
            .for_each(|(&(_, depth), cue)| cue.depth = depth);
        Self { cues, ..self }
    }

    /// Returns the rows of the cues of `ids` that no other of them holds,
    /// in order
    fn roots(&self, ids: &[CueId]) -> Vec<usize> {
        let rows: Vec<usize> = ids
            .iter()
            .filter_map(|&id| self.position(id))
            .sorted_unstable()
            .dedup()
            .collect();
        let groups = self.groups();
        rows.iter()
            .filter(|&&row| {
                !rows
                    .iter()
                    .any(|&above| above < row && groups.extent(above).contains(&row))
            })
            .copied()
            .collect()
    }

    pub(super) fn indented(self, ids: &[CueId]) -> Self {
        let roots = self.roots(ids);
        roots.into_iter().fold(self, |list, row| {
            let depths = list.depths();
            let allowed = row.checked_sub(1).map_or(0, |above| {
                depths[above].saturating_add(u8::from(list.cues[above].kind == Kind::Group))
            });
            let extent = list.extent(row);
            // No depth is left for a block that already lies as deep as one can
            if depths[row] >= allowed || depths[extent.clone()].contains(&u8::MAX) {
                return list;
            }
            let cues = list
                .cues
                .into_iter()
                .enumerate()
                .map(|(index, cue)| {
                    if extent.contains(&index) {
                        Cue {
                            depth: depths[index] + 1,
                            ..cue
                        }
                    } else {
                        cue
                    }
                })
                .collect();
            Self { cues, ..list }
        })
    }

    pub(super) fn outdented(self, ids: &[CueId]) -> Self {
        let roots: Vec<CueId> = self
            .roots(ids)
            .into_iter()
            .map(|row| self.cues[row].id)
            .collect();
        roots.into_iter().rev().fold(self, |list, id| {
            let (Some(row), Some(group)) = (list.position(id), list.group_of(id).map(|g| g.id))
            else {
                return list;
            };
            let depths = list.depths();
            let extent = list.extent(row);
            let mut cues = list.cues;
            let taken: Vec<Cue> = cues
                .drain(extent.clone())
                .zip(&depths[extent])
                .map(|(cue, &depth)| Cue {
                    depth: depth - 1,
                    ..cue
                })
                .collect();
            let rest = Self { cues, ..list };
            let end = rest
                .position(group)
                .map_or(rest.cues.len(), |at| rest.extent(at).end);
            let mut cues = rest.cues;
            cues.splice(end..end, taken);
            Self { cues, ..rest }
        })
    }
}
