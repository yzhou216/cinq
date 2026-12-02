// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Bench, Command, RAMP, RATE, SOUND, gains, steady};

/// Renders blocks of `sizes` frames in turn, as a device that asks for odd
/// counts of frames does, and returns every channel
fn blocks(bench: &mut Bench, sizes: &[usize]) -> Vec<Vec<f32>> {
    let channels = bench.channels;
    let out: Vec<f32> = sizes
        .iter()
        .flat_map(|&frames| {
            let mut block = vec![1.0; frames * channels];
            bench.mix.render(&mut block);
            block
        })
        .collect();
    (0..channels)
        .map(|channel| {
            out.iter()
                .skip(channel)
                .step_by(channels)
                .copied()
                .collect()
        })
        .collect()
}

/// Returns 1500 frames of a sound that crosses from the first channel to the
/// second as the blocks of `sizes` ask for them
fn crossing(sizes: &[usize]) -> Vec<Vec<f32>> {
    let mut bench = Bench::new(2).play(1, gains(2, &[(0, [1.0, 0.0])]));
    blocks(&mut bench, &[64]);
    let sent = bench
        .commands
        .push(Command::Route(1, gains(2, &[(1, [1.0, 0.0])])));
    assert!(sent.is_ok(), "the ring takes the command");
    blocks(&mut bench, sizes)
}

#[test]
fn crossing_is_the_same_in_blocks_of_any_size_that_a_device_asks_for() {
    let whole = crossing(&[1500]);
    let ones = vec![1; 1500];
    [
        &[512, 512, 476][..],
        &[513, 7, 980],
        &[3, 1497],
        &[1499, 1],
        &ones[..],
    ]
    .into_iter()
    .for_each(|sizes| {
        let split = crossing(sizes);
        whole.iter().zip(&split).for_each(|(want, got)| {
            assert_eq!(want.len(), got.len());
            assert!(
                want.iter().zip(got).all(|(a, b)| (a - b).abs() < 1e-4),
                "blocks of {:?}",
                &sizes[..sizes.len().min(4)]
            );
        });
    });
    assert!(
        whole[0]
            .iter()
            .zip(&whole[1])
            .all(|(old, new)| (old + new - SOUND.left).abs() < 1e-3)
    );
    assert!(steady(&whole[1][RAMP..], SOUND.left));
}

#[test]
fn sound_that_ends_inside_a_block_is_silent_after_its_last_frame() {
    let mut bench = Bench::new(2).play(1, gains(2, &[(0, [1.0, 0.0]), (1, [0.0, 1.0])]));
    let frames = RATE as usize;
    let out = blocks(&mut bench, &[frames - 100, 300, 512]);
    assert!(steady(&out[0][..frames - 8], SOUND.left));
    assert!(steady(&out[1][..frames - 8], SOUND.right));
    out.iter().for_each(|channel| {
        assert!(
            channel[frames + 8..]
                .iter()
                .all(|sample| sample.abs() < 1e-6),
            "{:?}",
            &channel[frames..frames + 12]
        );
    });
}

#[test]
fn render_of_samples_that_no_frames_divide_answers_without_a_panic() {
    let mut bench = Bench::new(2).play(1, gains(2, &[(0, [1.0, 0.0])]));
    let mut odd = [1.0_f32; 5];
    bench.mix.render(&mut odd);
    assert!(odd.iter().all(|sample| sample.abs() <= 1.0));
    assert_eq!(odd[4], 0.0, "a half frame carries no sound");
    bench.mix.render(&mut [0.0_f32; 0]);
    let mut three = Bench::new(3).play(1, gains(3, &[(2, [1.0, 0.0])]));
    let mut out = [1.0_f32; 3 * 7 + 2];
    three.mix.render(&mut out);
    assert!(
        out[..21]
            .chunks(3)
            .all(|frame| frame[0] == 0.0 && frame[1] == 0.0)
    );
}

#[test]
fn device_of_many_channels_plays_on_the_last_ones_across_the_chunks_of_a_render() {
    let mut bench = Bench::new(64).play(1, gains(64, &[(63, [1.0, 0.0]), (40, [0.0, 1.0])]));
    let channels = blocks(&mut bench, &[1000]);
    assert!(steady(&channels[63], SOUND.left));
    assert!(steady(&channels[40], SOUND.right));
    assert!(
        channels
            .iter()
            .enumerate()
            .filter(|(channel, _)| ![40, 63].contains(channel))
            .all(|(_, samples)| samples.iter().all(|sample| *sample == 0.0))
    );
}
