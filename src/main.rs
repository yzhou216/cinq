// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cue-based show controller in the spirit of QLab
//!
//! Audio cues play sound files, video cues play video files on a stage
//! window, where picture cues show picture files, light cues fade the
//! instruments of a light patch, fade cues change the level of a playing
//! audio or video cue and fade out the pictures of the cues that they stop,
//! start cues start another cue and pause cues pause it, devamp cues let a
//! looping cue leave its loop, stop cues end another cue, GoTo cues move
//! standby to another cue, group cues fire the cues that they hold all at
//! once, network cues send OSC messages, and wait and memo cues pace and
//! annotate the show.
//! GO fires the standby cue together with every cue that auto-continue or
//! auto-follow chains to it.  Selection and standby are independent:
//! inspecting a cue never changes what the next GO fires.
//!
//! The back end in [`back`] holds the show, every rule for changing it, and
//! the audio, video, light, and network output, and it does not depend on
//! iced.  The front end in [`front`] draws the show and the stage with iced
//! and turns operator input into back-end commands.  The command line in
//! [`cli`] names the show to open, and can name the directory that
//! config.toml comes from, or asks for the list of audio devices instead.

mod atomic;
mod back;
mod cli;
mod front;
mod held;
mod lock;
mod survive;
#[cfg(test)]
mod testing;
mod warn;
// App bundle, logo, and manual pages, which only the build script lays out,
// draws, and renders, compiled here for their tests
#[cfg(test)]
mod bundle;
#[cfg(test)]
mod logo;
#[cfg(test)]
mod man;
// Polling of the tests for what another thread does
#[cfg(test)]
mod waiting;

use std::{
    io::{self, Write},
    process::ExitCode,
};

use clap::Parser;

fn main() -> ExitCode {
    // Standard error is written by a thread, which must finish before the
    // program ends, whether main returns or panics
    let _drain = held::Drain;
    let cli = cli::Cli::parse();
    if cli.audio_devices {
        return audio_devices();
    }
    match front::run(cli.config_dir, cli.show) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failed(&words(error)),
    }
}

/// Returns what failed in words of cinq's own, since iced's message names
/// "the application", and the reason that iced leaves out of it
fn words(error: iced::Error) -> String {
    let (failure, reason) = match error {
        iced::Error::ExecutorCreationFailed(reason) => {
            ("cannot start the executor", reason.to_string())
        }
        iced::Error::WindowCreationFailed(reason) => {
            ("cannot create the window", reason.to_string())
        }
        iced::Error::GraphicsCreationFailed(reason) => {
            ("cannot create the graphics context", reason.to_string())
        }
    };
    format!("{failure}: {reason}")
}

/// Queues `message` for standard error, which [`main`] drains as it ends,
/// and returns the status of a failure.  A write that fails, as to a closed
/// pipe or a full disk, leaves the status as it is, where `eprintln!` would
/// panic and end with another, and one that never returns delays the end by
/// no more than the patience of [`held::drain`].
fn failed(message: &str) -> ExitCode {
    held::write(format!("cinq: {message}\n").as_bytes());
    ExitCode::FAILURE
}

/// Lists the ID and the name of each audio device on standard output, one
/// device to a line
fn audio_devices() -> ExitCode {
    match listed(back::audio_devices(), &mut io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failed(&format!("cannot list the audio devices: {error}")),
    }
}

/// Name with the characters that would split its line or its fields written
/// as backslash escapes, so that a script cutting at the tab reads it whole
fn escaped(name: &str) -> String {
    name.chars()
        .map(|character| match character {
            '\\' => "\\\\".into(),
            '\t' => "\\t".into(),
            '\n' => "\\n".into(),
            '\r' => "\\r".into(),
            other => other.to_string(),
        })
        .collect()
}

/// Writes `devices` to `output`, one device to a line
fn listed(
    devices: Result<Vec<back::ListedDevice>, String>,
    output: &mut impl Write,
) -> Result<(), String> {
    devices.and_then(|devices| {
        devices
            .iter()
            .try_for_each(|device| writeln!(output, "{}\t{}", device.id, escaped(&device.name)))
            // Reader that stops early, as head does, is no failure
            .or_else(|error| match error.kind() {
                io::ErrorKind::BrokenPipe => Ok(()),
                _ => Err(error),
            })
            .map_err(|error| error.to_string())
    })
}

#[cfg(test)]
mod tests;
