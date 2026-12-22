// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use clap::{CommandFactory, Parser, error::ErrorKind};
use clap_complete::{Generator, Shell};
use clap_complete_nushell::Nushell;
use strum::VariantArray;

use super::Cli;
use crate::back::Kind;

const DESKTOP_ENTRY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/share/applications/cinq.desktop"
));

#[test]
fn command_line_is_well_formed() {
    Cli::command().debug_assert();
}

#[test]
fn audio_devices_are_listed_only_by_themselves() {
    let listing = Cli::try_parse_from(["cinq", "--audio-devices"]).map(|cli| cli.audio_devices);
    assert!(matches!(listing, Ok(true)));
    let mixed = [
        ["cinq", "--audio-devices", "show.cinq"],
        ["cinq", "--audio-devices", "--config-dir=."],
    ];
    let refused: Vec<_> = mixed
        .iter()
        .map(|args| {
            Cli::try_parse_from(args)
                .map(|_| ())
                .map_err(|error| error.kind())
        })
        .collect();
    assert_eq!(refused, [Err(ErrorKind::ArgumentConflict); 2]);
}

#[test]
fn completions_of_every_shell_offer_the_options() {
    let lacking: Vec<&str> = [
        ("bash", script(Shell::Bash)),
        ("zsh", script(Shell::Zsh)),
        ("fish", script(Shell::Fish)),
        ("Nushell", script(Nushell)),
    ]
    .into_iter()
    .filter(|(_, script)| !script.contains("config-dir"))
    .map(|(shell, _)| shell)
    .collect();
    assert!(lacking.is_empty(), "{lacking:?} offer no --config-dir");
}

fn script(generator: impl Generator) -> String {
    let mut script = Vec::new();
    clap_complete::generate(generator, &mut Cli::command(), "cinq", &mut script);
    String::from_utf8(script).expect("completions are text")
}

#[test]
fn desktop_entry_names_describes_and_runs_cinq_as_its_manifest_does() {
    let value = |key: &str| {
        DESKTOP_ENTRY
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
    };
    assert_eq!(value("Name"), Some(env!("CARGO_PKG_NAME")));
    assert_eq!(value("Icon"), Some(env!("CARGO_PKG_NAME")));
    assert_eq!(value("Comment"), Some(env!("CARGO_PKG_DESCRIPTION")));
    assert_eq!(value("Exec"), Some(concat!(env!("CARGO_PKG_NAME"), " %f")));
}

#[test]
fn build_lays_out_the_share_directory_of_a_prefix() {
    // Build that finds no `.cargo/config.toml`, as one run from another
    // directory, lays out nothing
    let Some(share) = option_env!("CINQ_SHARE_DIR").filter(|share| !share.is_empty()) else {
        return;
    };
    let missing: Vec<&str> = [
        "man/man1/cinq.1",
        "man/man5/cinq.5",
        "man/man5/cinq-show.5",
        "bash-completion/completions/cinq",
        "zsh/site-functions/_cinq",
        "fish/vendor_completions.d/cinq.fish",
        "nushell/vendor/autoload/cinq.nu",
        // Icon that the desktop entry names
        concat!(
            "icons/hicolor/scalable/apps/",
            env!("CARGO_PKG_NAME"),
            ".svg"
        ),
        "applications/cinq.desktop",
        "mime/packages/cinq.xml",
    ]
    .into_iter()
    .filter(|file| !Path::new(share).join(file).is_file())
    .collect();
    assert!(missing.is_empty(), "{share} lacks {missing:?}");
}

#[test]
fn build_for_darwin_lays_out_the_app_bundle_beside_the_share_directory() {
    // Builds for other systems lay out no bundle
    let Some(share) = option_env!("CINQ_SHARE_DIR")
        .filter(|share| !share.is_empty() && cfg!(target_os = "macos"))
    else {
        return;
    };
    let contents = Path::new(share)
        .with_file_name("Applications")
        .join("cinq.app/Contents");
    let missing: Vec<&str> = ["Info.plist", "MacOS", "Resources/cinq.icns"]
        .into_iter()
        .filter(|path| !contents.join(path).exists())
        .collect();
    assert!(
        missing.is_empty(),
        "{} lacks {missing:?}",
        contents.display()
    );
}

#[test]
fn config_dir_takes_its_directory_after_an_equals_sign_or_a_space() {
    let config_dir = |args: &[&str]| Cli::try_parse_from(args).map(|cli| cli.config_dir).ok();
    let directory = Some(Some(PathBuf::from("/config")));
    assert_eq!(config_dir(&["cinq"]), Some(None));
    assert_eq!(config_dir(&["cinq", "--config-dir=/config"]), directory);
    assert_eq!(config_dir(&["cinq", "--config-dir", "/config"]), directory);
    assert_eq!(config_dir(&["cinq", "--config-dir"]), None);
}

#[test]
fn version_tells_the_copyright_and_license() {
    let version = Cli::command().render_long_version();
    assert!(
        version.contains("Copyright (C) 2026 Yiyu Zhou"),
        "{version}"
    );
    assert!(version.contains("License GPLv3+"), "{version}");
}

#[test]
fn empty_show_is_refused_rather_than_taken_for_a_file() {
    let show = Cli::try_parse_from(["cinq", ""]).map(|cli| cli.show);
    assert!(
        !matches!(show, Ok(Some(_))),
        "an empty name opens a new show whose saves go to no file: {show:?}"
    );
}

#[test]
fn description_names_every_kind_of_cue() {
    let description = super::LONG_ABOUT.to_lowercase();
    let unnamed: Vec<String> = Kind::VARIANTS
        .iter()
        .map(ToString::to_string)
        .filter(|kind| !description.contains(&kind.to_lowercase()))
        .collect();
    assert!(unnamed.is_empty(), "{unnamed:?} missing from --help");
}

#[test]
fn empty_config_dir_is_refused() {
    let refused = Cli::try_parse_from(["cinq", "--config-dir="])
        .map(|cli| cli.config_dir)
        .expect_err("an empty directory is refused");
    assert_eq!(refused.kind(), ErrorKind::ValueValidation);
    assert!(
        refused.to_string().contains("must not be empty"),
        "{refused}"
    );
}
