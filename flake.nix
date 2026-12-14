{
  description = "Open NLCS Studio development shell (Rust workspace: nlcs_core, nlcs_ocs_plugin, tools)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    self,
    nixpkgs,
    flake-utils,
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        pkgs = import nixpkgs {inherit system;};
      in {
        devShells.default = pkgs.mkShell {
          # No exact rustc pin needed: Open CAD Studio's plugin API is v14+,
          # which runs the runner loop in the plugin's own code and crosses
          # no raw Rust ABI over the IPC boundary, so the plugin's compiler no
          # longer has to match the host's (see docs/opencad/FASE0.md,
          # question 6 / "Compatibility from API v14").
          packages = with pkgs; [
            cargo
            rustc
            clippy
            rustfmt
            rust-analyzer
            pkg-config
          ];

          RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
        };
      }
    );
}
