// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ops::Range;

use super::*;

fn next(seed: &mut u64, bound: u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed % bound
}

/// Returns lists of up to 40 cues, a third of them groups, at depths that
/// the rows above them do not always allow, some of the groups collapsed
fn lists() -> Vec<CueList> {
    let mut seed = 0x2545_F491_4F6C_DD1D;
    (0..300)
        .map(|_| {
            let length = next(&mut seed, 41);
            let cues = (1..=length)
                .map(|id| {
                    let kind = if next(&mut seed, 3) == 0 {
                        Kind::Group
                    } else {
                        Kind::Memo
                    };
                    Cue::new(CueId(id as u32), id.to_string(), kind, "Cue")
                        .depth(next(&mut seed, 4) as u8)
                        .collapsed(next(&mut seed, 2) == 0)
                        .build()
                })
                .collect();
            CueList::new("Main", cues)
        })
        .collect()
}

/// Returns the rows that the row `index` takes, by a walk below it
fn extent_of(depths: &[u8], index: usize) -> Range<usize> {
    let end = depths.get(index).map_or(index, |&depth| {
        depths[index + 1..]
            .iter()
            .position(|&below| below <= depth)
            .map_or(depths.len(), |offset| index + 1 + offset)
    });
    index..end
}

/// Returns the group that holds the cue `id`, by a walk above it
fn group_above(list: &CueList, depths: &[u8], id: CueId) -> Option<CueId> {
    let index = list.position(id)?;
    let depth = depths[index].checked_sub(1)?;
    let above = depths[..index].iter().rposition(|&above| above == depth)?;
    list.cues.get(above).map(|cue| cue.id)
}

/// Returns the cues that the group `id` holds, by a walk below it
fn held_by(list: &CueList, depths: &[u8], id: CueId) -> Vec<CueId> {
    list.position(id)
        .map(|index| extent_of(depths, index))
        .map_or_else(Vec::new, |rows| {
            list.cues[rows].iter().skip(1).map(|cue| cue.id).collect()
        })
}

#[test]
fn a_single_walk_answers_the_group_and_the_extent_of_every_row_as_a_walk_for_each_does() {
    lists().iter().for_each(|list| {
        let depths = list.depths();
        let groups = list.groups();
        (0..=list.cues.len()).for_each(|index| {
            assert_eq!(groups.extent(index), extent_of(&depths, index), "{index}");
        });
        list.cues.iter().for_each(|cue| {
            assert_eq!(
                groups.group_of(cue.id).map(|group| group.id),
                group_above(list, &depths, cue.id),
                "group of {:?}",
                cue.id
            );
            let members: Vec<_> = groups.members(cue.id).iter().map(|cue| cue.id).collect();
            assert_eq!(members, held_by(list, &depths, cue.id), "{:?}", cue.id);
            assert_eq!(groups.position(cue.id), list.position(cue.id));
        });
    });
}

#[test]
fn a_group_holds_the_cues_that_a_walk_finds_and_no_others() {
    lists().iter().for_each(|list| {
        let depths = list.depths();
        let groups = list.groups();
        list.cues.iter().for_each(|group| {
            let held = held_by(list, &depths, group.id);
            list.cues.iter().for_each(|cue| {
                assert_eq!(
                    groups.holds(group.id, cue.id),
                    held.contains(&cue.id),
                    "{:?} in {:?}",
                    cue.id,
                    group.id
                );
            });
        });
    });
}

#[test]
fn the_collapsed_groups_that_hide_a_cue_are_those_that_a_walk_finds() {
    lists().iter().for_each(|list| {
        let depths = list.depths();
        let groups = list.groups();
        list.cues.iter().for_each(|cue| {
            let hiding: Vec<CueId> =
                std::iter::successors(group_above(list, &depths, cue.id), |&group| {
                    group_above(list, &depths, group)
                })
                .filter(|&group| {
                    list.cues
                        .iter()
                        .any(|held| held.id == group && held.collapsed)
                })
                .collect();
            assert_eq!(groups.hiding(cue.id), hiding, "{:?}", cue.id);
        });
    });
}

#[test]
fn a_cue_that_the_list_lacks_has_no_group_no_members_and_no_row() {
    let list = &lists()[7];
    let groups = list.groups();
    let none = CueId(9_999);
    assert!(groups.group_of(none).is_none());
    assert!(groups.members(none).is_empty());
    assert_eq!(groups.position(none), None);
    assert!(!groups.holds(none, none));
}

/// Returns a start cue in the group 1 that aims at `target`, and waits as
/// many seconds as its identity says
fn starting(id: u32, target: u32) -> Cue {
    Cue {
        target: Some(CueId(target)),
        pre_wait: (id as f32).into(),
        ..Cue::new(CueId(id), id.to_string(), Kind::Start, "Start")
            .depth(1)
            .build()
    }
}

#[test]
fn a_group_finds_the_targets_of_its_cues_in_its_own_list_without_a_search_of_every_list() {
    let memo = |id: u32| Cue::new(CueId(id), id.to_string(), Kind::Memo, "Memo").build();
    let group = Cue::new(CueId(1), "1", Kind::Group, "Group").build();
    let list = CueList::new(
        "Main",
        std::iter::once(group)
            .chain((2..=40).map(|id| starting(id, 50 + id % 3)))
            // A target of another list plays, and one that is gone does not
            .chain([starting(41, 900), starting(142, 901)])
            .chain((50..53).map(memo))
            .collect(),
    );
    let elsewhere = CueList::new("Other", vec![memo(900)]);
    let asked = std::cell::RefCell::new(Vec::new());
    let find = |id: CueId| {
        asked.borrow_mut().push(id);
        list.cues
            .iter()
            .chain(&elsewhere.cues)
            .find(|cue| cue.id == id)
    };
    let action = list.groups().action_of(&list.cues[0], &find);
    assert_eq!(action, 41.0);
    // Only the targets that the list lacks go to the search of every list
    assert_eq!(*asked.borrow(), [CueId(900), CueId(901)]);
}
