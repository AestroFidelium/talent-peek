{
  description = "Talent Peek: a Twitch extension that shows the streamer's Heroes of the Storm match live";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

        rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

        # TDD + fuzzing + coverage + mutation testing. nextest is the only blessed runner.
        # dbus: the CLI tests start a private dbus-daemon for a fake Secret Service.
        testTools = with pkgs; [
          cargo-nextest
          cargo-bolero
          cargo-llvm-cov
          cargo-mutants
          dbus
        ];

        # Everything the gate runs (tools/gate).
        lintTools = with pkgs; [
          cargo-deny
          cargo-machete
          typos
          nixfmt
          statix
          deadnix
        ];

        cargo-codspeed = pkgs.cargo-codspeed.overrideAttrs (_: {
          doCheck = false; # its own tests fail to build on current nightly (as in atelier)
        });

        # No optimisation without a number: divan under CodSpeed + a profiler.
        perfTools = [
          cargo-codspeed
          pkgs.samply
        ];

        nativeTools = with pkgs; [
          mold
          clang
        ];

        # secret-tool: tools/store-secret.sh puts the extension secret into KeePassXC.
        secretTools = [ pkgs.libsecret ];
      in
      {
        devShells.default = pkgs.mkShell {
          packages = [
            rust
          ]
          ++ testTools
          ++ lintTools
          ++ perfTools
          ++ nativeTools
          ++ secretTools;

          # Versioned hooks in .githooks/: pre-commit runs `tools/gate quick`,
          # commit-msg enforces Conventional Commits. Fix hooks there, never in .git/hooks.
          shellHook = ''
            git config core.hooksPath .githooks 2>/dev/null || true
          '';
        };

        formatter = pkgs.nixfmt;
      }
    );
}
