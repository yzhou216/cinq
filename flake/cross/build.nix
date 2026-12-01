# SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
#
# SPDX-License-Identifier: GPL-3.0-or-later

# Cargo cross build of cinq, given the platform and the install step
{
  inputs,
  config,
  lib,
  pkgs,
  crate,
  sourceDateEpoch,
}:
let
  # Rust's own toolchain of the release that Nixpkgs builds rustc
  # from, with the standard libraries for Apple silicon and Windows,
  # which Nixpkgs cannot build on GNU/Linux
  rust = (inputs.rust-overlay.lib.mkRustBin { } pkgs).stable.${pkgs.rustc.version}.minimal.override {
    targets = [
      "aarch64-apple-darwin"
      "aarch64-pc-windows-gnullvm"
      "x86_64-pc-windows-gnullvm"
    ];
  };
in
# cinq that cargo cross-builds for `platform`, which `install` lays
# out from the directory that the build leaves the program in
{
  platform,
  env,
  install,
  features ? [ ],
  defaultFeatures ? true,
  cargoDeps ? config.packages.cinq.cargoDeps,
  prepare ? "",
}:
let
  target = platform.rust.rustcTarget;
in
pkgs.stdenv.mkDerivation {
  pname = "${crate.name}-${platform.system}";
  inherit (crate) version;
  inherit (config.packages.cinq) src;
  inherit cargoDeps;

  nativeBuildInputs = [
    rust
  ]
  ++ (with pkgs; [
    rustPlatform.cargoSetupHook
    scdoc
  ]);

  env = env // {
    SOURCE_DATE_EPOCH = sourceDateEpoch;
  };

  buildPhase = ''
    runHook preBuild
    ${prepare}
    cargo build --frozen --release --target ${target} ${
      lib.optionalString (!defaultFeatures) "--no-default-features"
    } ${lib.optionalString (features != [ ]) "--features ${lib.concatStringsSep "," features}"}
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
    ${install "target/${target}/release"}
    runHook postInstall
  '';
}
