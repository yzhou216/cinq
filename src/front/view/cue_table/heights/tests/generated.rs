// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::back::{Cue, CueId, Kind};

/// Random numbers that every run of a test gets the same of
struct Dice(u64);

impl Dice {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % most
    }

    /// Returns a word of up to `longest` characters, some of which are
    /// wide, accented, or break after a hyphen, a dot, or a slash
    fn word(&mut self, longest: usize) -> String {
        const PIECES: [&str; 14] = [
            "a", "W", "i", "m", "0", "-", ".", "/", "_", "e", "\u{e9}", "\u{65e5}", "\u{672c}", "x",
        ];
        (0..=self.below(longest))
            .map(|_| PIECES[self.below(PIECES.len())])
            .collect()
    }

    fn text(&mut self, words: usize, longest: usize) -> String {
        (0..=self.below(words))
            .map(|_| self.word(longest))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Returns a list of `count` cues of every kind, with names and files of
/// every length, in groups that hold groups, some of them collapsed
pub(in crate::front::view::cue_table) fn cues(count: u32, groups: bool) -> Vec<Cue> {
    let mut dice = Dice(7);
    let mut depth = 0_u8;
    (1..=count)
        .map(|id| {
            let kind = match dice.below(9) {
                0 if groups => Kind::Group,
                1 => Kind::Light,
                2 => Kind::Network,
                3 => Kind::Memo,
                4 if id > 1 => Kind::Start,
                5 => Kind::Picture,
                _ => Kind::Audio,
            };
            // A group opens a level, and a few cues later the level closes
            let at = depth;
            depth = match (kind, dice.below(6)) {
                (Kind::Group, _) if depth < 2 => depth + 1,
                (_, 0) => depth.saturating_sub(1),
                _ => depth,
            };
            let name = match dice.below(5) {
                0 => dice.word(120),
                1 => "Cue".to_owned(),
                _ => dice.text(14, 12),
            };
            let file = matches!(kind, Kind::Audio | Kind::Picture)
                .then(|| format!("{}.wav", dice.word(70)));
            let message = (kind == Kind::Network).then(|| dice.text(12, 9));
            let target =
                (kind == Kind::Start).then(|| CueId(1 + dice.below(id as usize - 1) as u32));
            let collapsed = kind == Kind::Group && dice.below(3) == 0;
            Cue::new(CueId(id), dice.word(6), kind, name)
                .depth(at)
                .maybe_file(file)
                .maybe_message(message)
                .maybe_target(target)
                .collapsed(collapsed)
                .build()
        })
        .collect()
}
