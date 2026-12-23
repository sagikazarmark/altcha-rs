{ config, ... }:

{
  # Also supplies wasm-bindgen-test-runner for the workspace's browser tests.
  dioxus = {
    enable = true;
    cargoLock = ./Cargo.lock;
  };

  processes."demo:serve" = {
    cwd = "${config.git.root}/demo";
    ports.http.allocate = 8080;
    exec = "just serve --port ${toString config.processes."demo:serve".ports.http.value}";
  };
}
