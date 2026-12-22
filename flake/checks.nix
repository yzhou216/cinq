# SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
#
# SPDX-License-Identifier: GPL-3.0-or-later

{ inputs, ... }:
{
  imports = [ inputs.treefmt-nix.flakeModule ];

  perSystem =
    {
      config,
      lib,
      pkgs,
      system,
      crate,
      rustfmt,
      ...
    }:
    let
      # Package's sources, vendored crates, and toolchain, with `command` run
      # in place of its build, tests, and installation
      cargoCheck =
        name: tools: command:
        config.packages.cinq.overrideAttrs (old: {
          pname = "${old.pname}-${name}";
          nativeBuildInputs = old.nativeBuildInputs ++ tools;
          buildPhase = ''
            runHook preBuild
            ${command}
            runHook postBuild
          '';
          doCheck = false;
          installPhase = "touch $out";
          dontFixup = true;
        });
    in
    {
      checks = {
        cinq = config.packages.cinq; # Its build runs the tests
        # Lints of every target, among them incompatible_msrv, which holds
        # the standard library to the rust-version of Cargo.toml
        clippy = cargoCheck "clippy" [ pkgs.clippy ] ''
          cargo clippy --frozen --all-targets -- --deny warnings
        '';
        # Documentation of every item, whose links all resolve
        rustdoc = cargoCheck "rustdoc" [ ] ''
          RUSTDOCFLAGS='--deny warnings' cargo doc --frozen --document-private-items --no-deps
        '';
        reuse = pkgs.runCommandLocal "reuse-lint" { nativeBuildInputs = [ pkgs.reuse ]; } ''
          reuse --root ${../.} lint
          touch "$out"
        '';
      }
      # Tutorial where this system builds it itself, rather than a builder
      // lib.optionalAttrs (config.packages.doc.system == system) { inherit (config.packages) doc; };

      treefmt = {
        projectRootFile = "flake.nix";
        programs = {
          nixfmt.enable = true;
          rumdl-format.enable = true;
          rustfmt = {
            enable = true;
            package = rustfmt;
            inherit (crate) edition;
          };
          taplo.enable = true;
          xmllint.enable = true;
          yamlfmt = {
            enable = true;
            settings.formatter.retain_line_breaks_single = true; # Blank line after the license
          };
        };
      };
    };
}
