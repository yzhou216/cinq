// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod checks;
mod commands;
mod dice;
mod replay;
mod show;

/// Returns what a seed does wrong, if anything, with the fewest commands
/// that do it, each as it is written
fn report(seed: u64, steps: usize) -> Option<String> {
    let commands = replay::commands(seed, steps);
    replay::verdict(&commands).err()?;
    let shrunk = replay::shrunk(commands);
    let error = replay::verdict(&shrunk).unwrap_err();
    let lines: Vec<String> = shrunk
        .iter()
        .map(|command| format!("{command:?}").chars().take(500).collect())
        .collect();
    Some(format!(
        "seed {seed}: {error}\nfewest commands, {}:\n{}",
        shrunk.len(),
        lines.join("\n")
    ))
}

#[test]
fn long_random_sequences_keep_the_show_whole() {
    let reports: Vec<String> = (1..=3).filter_map(|seed| report(seed, 100)).collect();
    assert!(reports.is_empty(), "{}", reports.join("\n\n"));
}

#[test]
#[ignore = "sweeps many seeds, set CINQ_SEEDS to the count"]
fn many_random_sequences_keep_the_show_whole() {
    let count: u64 = std::env::var("CINQ_SEEDS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(100);
    let workers = std::thread::available_parallelism().map_or(2, usize::from) as u64;
    let reports: Vec<String> = std::thread::scope(|scope| {
        (0..workers)
            .map(|worker| {
                scope.spawn(move || {
                    (1000..1000 + count)
                        .filter(|seed| seed % workers == worker)
                        .filter_map(|seed| report(seed, 400))
                        .collect::<Vec<String>>()
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|handle| handle.join().unwrap())
            .collect()
    });
    assert!(reports.is_empty(), "{}", reports.join("\n\n"));
}
