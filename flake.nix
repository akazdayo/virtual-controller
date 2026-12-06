{
  description = "Shell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
        rust = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rustfmt"
          ];
        };
        rustCross = pkgs.rust-bin.stable.latest.default.override {
          targets = [ crossTarget ];
        };
        crossTarget = "x86_64-unknown-linux-gnu";
        build = pkgs.writeShellApplication {
          name = "build-x86_64";
          runtimeInputs = [
            rustCross
            pkgs.cargo-zigbuild
            pkgs.zig
          ];
          text = ''
            exec cargo zigbuild --target ${crossTarget}.2.34 --release "$@"
          '';
        };
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = [
            rust
          ];
        };
        apps.build = {
          type = "app";
          program = "${build}/bin/build-x86_64";
        };
      }
    );
}
