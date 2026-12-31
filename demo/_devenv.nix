{ config, pkgs, ... }:

{
  env = {
    CF_SEND_TELEMETRY = "false";
    WRANGLER_SEND_METRICS = "false";
  };

  languages.javascript.npm.enable = true;

  # Also supplies wasm-bindgen-test-runner for the workspace's browser tests.
  dioxus = {
    enable = true;
    cargoLock = ./Cargo.lock;
  };

  worker-build = {
    enable = true;
    cargoLock = ./Cargo.lock;
    # Use the upstream derivation until nixpkgs provides worker-build 0.10.0.
    package = pkgs.worker-build.overrideAttrs (old: {
      version = "0.10.0";
      src = old.src.override {
        hash = "sha256-WWCkWwQY58IJMXe1h5+Fmwe1Rm3K7UqyWWvInUaMESU=";
      };
      cargoHash = "sha256-yHpagI6xuv3FY/pb9sC1jSRww8sY3uW0b7xaarmanbI=";
      buildInputs = old.buildInputs ++ [ pkgs.aws-lc ];
    });
  };

  processes."demo:serve" = {
    cwd = "${config.git.root}/demo";
    ports.http.allocate = 8080;
    exec = "just serve --port ${toString config.processes."demo:serve".ports.http.value}";
  };
}
