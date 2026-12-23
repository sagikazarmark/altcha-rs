{ pkgs, lib, ... }:

{
  imports = [ ./demo/_devenv.nix ];

  dotenv.enable = true;

  packages = with pkgs; [
    just
    jq

    cargo-audit
    cargo-deny
    cargo-hack
    cargo-release
    cargo-watch
  ];

  languages.rust = {
    enable = true;
    channel = "stable";
    targets = [ "wasm32-unknown-unknown" ];
    lld.enable = true;
  };

  # Node runs the worker drift test.
  languages.javascript.enable = true;

  profiles = {
    # The minimum supported Rust version, in place of the latest stable.
    msrv.module = {
      languages.rust.version = lib.mkForce (
        lib.versions.pad 3 (fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.rust-version
      );
    };
  };
}
