// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Bench, Command, FRAMES, RAMP, SOUND, gains, steady};

#[test]
fn sound_plays_on_the_channels_that_its_gains_name_and_nowhere_else() {
    let mut bench = Bench::new(4).play(1, gains(4, &[(2, [1.0, 0.0]), (3, [0.0, 1.0])]));
    let channels = bench.render();
    assert!(
        channels[0]
            .iter()
            .chain(&channels[1])
            .all(|sample| *sample == 0.0)
    );
    assert!(steady(&channels[2], SOUND.left), "{:?}", &channels[2][..12]);
    assert!(
        steady(&channels[3], SOUND.right),
        "{:?}",
        &channels[3][..12]
    );
}

#[test]
fn sounds_on_one_channel_add_up_and_a_mono_channel_takes_both_halves() {
    let mut bench = Bench::new(2)
        .play(1, gains(2, &[(0, [1.0, 0.0])]))
        .play(2, gains(2, &[(0, [1.0, 0.0]), (1, [0.5, 0.5])]));
    let channels = bench.render();
    assert!(steady(&channels[0], 2.0 * SOUND.left));
    assert!(steady(&channels[1], f32::midpoint(SOUND.left, SOUND.right)));
}

#[test]
fn routing_a_sound_crosses_over_ten_milliseconds_and_from_mid_ramp_without_a_jump() {
    let mut bench = Bench::new(2).play(1, gains(2, &[(0, [1.0, 0.0])]));
    bench.render();
    let route = |bench: &mut Bench, taps: &[(usize, [f32; 2])]| {
        let sent = bench.commands.push(Command::Route(1, gains(2, taps)));
        assert!(sent.is_ok(), "the ring takes the command");
    };
    route(&mut bench, &[(1, [1.0, 0.0])]);
    let crossing = bench.render();
    let whole = SOUND.left;
    // The two channels trade the level of the sound, which stays whole
    assert!(
        crossing[0]
            .iter()
            .zip(&crossing[1])
            .all(|(old, new)| (old + new - whole).abs() < 1e-3)
    );
    assert!(crossing[0].windows(2).all(|pair| pair[1] <= pair[0]));
    // Back from the middle of the ramp, which goes on from where it is
    route(&mut bench, &[(0, [1.0, 0.0])]);
    let back = bench.render();
    let before = (crossing[0][FRAMES - 1], crossing[1][FRAMES - 1]);
    assert!(
        (back[0][0] - before.0).abs() < 1e-2,
        "{} {}",
        back[0][0],
        before.0
    );
    assert!(
        (back[1][0] - before.1).abs() < 1e-2,
        "{} {}",
        back[1][0],
        before.1
    );
    assert!(
        back[0]
            .iter()
            .zip(&back[1])
            .all(|(a, b)| (a + b - whole).abs() < 1e-3)
    );
    let settled: Vec<_> = (0..3).flat_map(|_| bench.render().swap_remove(0)).collect();
    assert!(
        steady(&settled[RAMP - FRAMES..], whole),
        "it ends on the channel it was routed to"
    );
}
