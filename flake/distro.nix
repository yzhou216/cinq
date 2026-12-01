# SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
#
# SPDX-License-Identifier: GPL-3.0-or-later

{
  perSystem =
    {
      config,
      lib,
      pkgs,
      system,
      crate,
      sourceDateEpoch,
      darwinBuild,
      ...
    }:
    let
      nfpm = import ./distro/linux.nix {
        inherit
          config
          lib
          pkgs
          crate
          sourceDateEpoch
          ;
      };
      darwinPkg = import ./distro/darwin.nix {
        inherit
          config
          pkgs
          crate
          sourceDateEpoch
          darwinBuild
          ;
      };
    in
    {
      packages =
        lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux (lib.genAttrs [ "deb" "rpm" "archlinux" ] nfpm)
        // lib.optionalAttrs (pkgs.stdenv.hostPlatform.isLinux || system == "aarch64-darwin") {
          darwin-pkg = darwinPkg;
        };
    };
}
