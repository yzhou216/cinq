// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use iced::{
    Rectangle, Size,
    advanced::widget::{
        Operation,
        operation::{Outcome, black_box},
    },
};

use super::rectangle;
use crate::{
    back::{CueList, Workspace},
    front::{
        App, Message,
        view::{
            view,
            widget::{
                hint::{Act, Site, corners, visit::walk, width},
                probe::Rig,
            },
        },
    },
    testing::audio,
};

const SIZES: [(f32, f32); 3] = [(1024.0, 768.0), (800.0, 600.0), (1920.0, 1080.0)];

/// Returns the app with two cue lists of three cues, the first selected
fn two_lists() -> App {
    let cues = |ids: std::ops::Range<u32>| ids.map(audio).collect();
    let app = App {
        workspace: Workspace::new(vec![
            CueList::new("Main", cues(1..4)),
            CueList::new("Preshow", cues(20..23)),
        ]),
        ..App::default()
    };
    app.navigating(|navigation| navigation.with_selected(Some(crate::back::CueId(1))))
}

/// Returns the places that the walk finds in the main window of `app` at `size`
fn places(app: &App, (width, height): (f32, f32)) -> Vec<Site> {
    let mut rig = Rig::sized(view(app), Size::new(width, height));
    let mut visit = walk();
    rig.operate(&mut black_box::<Vec<Site>, ()>(&mut visit));
    match visit.finish() {
        Outcome::Some(found) => found,
        other => panic!("the walk returns what it found, not {other:?}"),
    }
}

fn sent(site: &Site, wanted: &Message) -> bool {
    matches!((&site.act, wanted), (Act::Send(sent), wanted)
        if std::mem::discriminant(sent) == std::mem::discriminant(wanted))
}

#[test]
fn every_cue_list_and_the_outputs_of_the_sidebar_take_a_place() {
    SIZES.into_iter().for_each(|size| {
        let found = places(&two_lists(), size);
        let lists = found
            .iter()
            .filter(|site| sent(site, &Message::SwitchList(0)))
            .count();
        assert_eq!(lists, 2, "{size:?}");
        // Outputs fall below the sidebar's fold at 800 by 600 with some fonts
        assert!(
            size.0 <= 800.0 || found.iter().any(|site| sent(site, &Message::ShowOutputs)),
            "{size:?}"
        );
    });
}

#[test]
fn the_buttons_of_go_and_panic_take_no_place() {
    SIZES.into_iter().for_each(|size| {
        let found = places(&two_lists(), size);
        assert!(
            !found
                .iter()
                .any(|site| sent(site, &Message::Go) || sent(site, &Message::Panic)),
            "{size:?}"
        );
    });
}

#[test]
fn every_place_is_in_the_window_and_no_two_share_their_bounds() {
    SIZES.into_iter().for_each(|(w, h)| {
        let window = Rectangle::with_size(Size::new(w, h));
        let found = places(&two_lists(), (w, h));
        assert!(!found.is_empty());
        found.iter().enumerate().for_each(|(at, site)| {
            assert!(window.contains(site.shown.position()), "{site:?}");
            assert!(
                found[at + 1..].iter().all(|other| other.at != site.at),
                "{:?} twice",
                site.act
            );
        });
    });
}

#[test]
fn the_labels_over_the_places_of_the_window_lie_apart() {
    SIZES.into_iter().for_each(|size| {
        let found = places(&two_lists(), size);
        // Labels of one length, as many letters as the places need of the fourteen
        let letters = (1_u32..).find(|&letters| 14_usize.pow(letters) >= found.len());
        let sized: Vec<_> = found
            .iter()
            .map(|site| (site.shown, letters.unwrap_or(1) as usize))
            .collect();
        let at = corners(&sized);
        let boxes: Vec<_> = at
            .iter()
            .zip(&sized)
            .map(|(at, (_, letters))| {
                rectangle(
                    at.x,
                    at.y,
                    width(*letters),
                    crate::front::view::line_height(),
                )
            })
            .collect();
        let crowded: Vec<_> = boxes
            .iter()
            .enumerate()
            .flat_map(|(index, one)| {
                boxes[index + 1..]
                    .iter()
                    .enumerate()
                    .filter(|(_, other)| one.intersects(other))
                    .map(move |(next, _)| (index, index + 1 + next))
            })
            .collect();
        assert!(crowded.is_empty(), "{size:?}: {crowded:?}");
    });
}
