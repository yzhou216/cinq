# SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
#
# SPDX-License-Identifier: GPL-3.0-or-later

{ inputs, ... }:
{
  perSystem =
    {
      config,
      lib,
      pkgs,
      system,
      crate,
      sourceDateEpoch,
      installBundle,
      signBundle,
      callCinq,
      ...
    }:
    let
      crossBuilt = import ./cross/build.nix {
        inherit
          inputs
          config
          lib
          pkgs
          crate
          sourceDateEpoch
          ;
      };
      windows = import ./cross/windows.nix { inherit config pkgs crossBuilt; };
      freebsd = import ./cross/freebsd.nix { inherit lib pkgs; };
      builds = {
        aarch64-darwin =
          (crossBuilt {
            platform = lib.systems.elaborate "aarch64-darwin";
            env = {
              SDKROOT = "${pkgs.apple-sdk.src}"; # Its package evaluates on Darwin alone
              CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER = "rust-lld";
            };
            install = release: ''
              install -D ${release}/cinq "$out/bin/cinq"
              cp -r target/share "$out"
              ${installBundle}
            '';
          }).overrideAttrs
            (
              {
                postFixup = signBundle;
              }
              # Apple's SDK again once the setup hooks have run on Darwin,
              # where the hook of Nixpkgs' SDK sets an SDK whose libiconv is
              # Nixpkgs', which a Mac without Nix lacks
              // lib.optionalAttrs pkgs.stdenv.buildPlatform.isDarwin {
                preBuild = "export SDKROOT=${pkgs.apple-sdk.src}";
              }
            );
        x86_64-windows = windows pkgs.pkgsCross.mingw-ucrt-x86_64-llvm;
        aarch64-windows = windows pkgs.pkgsCross.mingw-ucrt-aarch64;
        # Systems that Nixpkgs builds Rust's standard library for, whose
        # Nixpkgs cross-builds the flake's package
        x86_64-linux = callCinq pkgs.pkgsCross.gnu64;
        aarch64-linux = callCinq pkgs.pkgsCross.aarch64-multiplatform;
        riscv64-linux = callCinq pkgs.pkgsCross.riscv64;
        x86_64-freebsd = callCinq (freebsd "x86_64");
        # Rust's tier 3, which Nixpkgs leaves out of the platforms of what
        # Rust builds, though it builds Rust's compiler for it
        aarch64-freebsd = (callCinq (freebsd "aarch64")).overrideAttrs (old: {
          meta = old.meta // {
            platforms = [ "aarch64-freebsd" ];
          };
        });
      };
    in
    {
      # All but the system's own, whose name stays with its native build
      packages = lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux (removeAttrs builds [ system ]);
      # Program of the Darwin package, which links only what every Mac has
      _module.args.darwinBuild = builds.aarch64-darwin;
    };
}
