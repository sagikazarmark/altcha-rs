{ config, pkgs, lib, ... }:

{
  cachix.pull = [ "sagikazarmark-ci" ];
  dotenv.enable = true;

  env = {
    CF_SEND_TELEMETRY = "false";
    WRANGLER_SEND_METRICS = "false";
  };

  packages = with pkgs; [
    just
    actionlint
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
  languages.javascript = {
    enable = true;
    npm.enable = true;
  };

  # Also supplies wasm-bindgen-test-runner for the workspace's browser tests.
  dioxus = {
    enable = true;
    cargoLock = ./demo/Cargo.lock;
  };

  worker-build = {
    enable = true;
    cargoLock = ./demo/Cargo.lock;
  };

  processes."demo:serve" = {
    cwd = "${config.git.root}/demo";
    ports.http.allocate = 8080;
    exec = "just serve --port ${toString config.processes."demo:serve".ports.http.value}";
  };

  profiles = {
    # The minimum supported Rust version, in place of the latest stable.
    msrv.module = {
      languages.rust.version = lib.mkForce (
        lib.versions.pad 3 (fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.rust-version
      );
    };
  };

  outputs.demo = import ./demo/default.nix { inherit config pkgs; };
}
