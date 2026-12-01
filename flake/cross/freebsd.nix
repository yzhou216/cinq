# SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
#
# SPDX-License-Identifier: GPL-3.0-or-later

# Nixpkgs of FreeBSD on any processor
{ lib, pkgs }:
# Nixpkgs of FreeBSD on the processor `cpu`.  FreeBSD's libraries
# write their symbol maps with clang's cpp, which Nixpkgs runs for
# the system that builds them rather than for FreeBSD, and which on
# another processor rejects FreeBSD's flags and writes nothing, so
# that libthr lost pthread_create.  There the cpp takes FreeBSD's
# target, until NixOS/nixpkgs#584780 is fixed.
cpu:
let
  triple = "${cpu}-unknown-freebsd";
in
if pkgs.stdenv.hostPlatform.parsed.cpu.name == cpu then
  pkgs.pkgsCross."${cpu}-freebsd"
else
  import pkgs.path {
    localSystem = pkgs.stdenv.hostPlatform;
    crossSystem.config = triple;
    crossOverlays = [
      (final: prev: {
        freebsd = prev.freebsd.overrideScope (
          _: freebsd: {
            mkDerivation = lib.makeOverridable (
              attrs:
              freebsd.mkDerivation (
                attrs
                // {
                  # Script rather than flags, since bmake splits
                  # them off into flags of its own
                  env = {
                    CPP = final.buildPackages.writeShellScript "${triple}-cpp" ''exec ${triple}-cpp --target=${triple} "$@"'';
                  }
                  // attrs.env or { };
                }
              )
            );
          }
        );
      })
    ];
  }
