{ config, pkgs }:

let
  common = {
    src = pkgs.lib.fileset.toSource {
      root = ../.;
      fileset = pkgs.lib.fileset.unions [
        ../Cargo.lock
        ../Cargo.toml
        ../README.md
        ../crates
        ./Cargo.lock
        ./Cargo.toml
        ./Dioxus.toml
        ./README.md
        ./_headers
        ./assets
        ./examples/fullstack/Cargo.toml
        ./examples/fullstack/src
        ./package-lock.json
        ./package.json
        ./index.html
        ./src
        ./worker/Cargo.toml
        ./worker/src
      ];
    };
    env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
    cargoRoot = "demo";
  };
  web = config.dioxus.import ./. (common // {
    buildAndTestSubdir = "demo";
    dxFlags = [ "--locked" "--debug-symbols" "false" ];
    postInstall = ''
      cp crates/dioxus-altcha/src/worker.js "$out/public/altcha-worker.js"
      cp demo/_headers "$out/public/"
    '';
  });
  worker = config.worker-build.import ./. (common // {
    buildAndTestSubdir = "demo/worker";
  });
in
pkgs.runCommand "demo" { } ''
  mkdir -p "$out/worker"
  cp -R ${web}/public "$out/public"
  cp ${worker}/index.js ${worker}/index_bg.wasm "$out/worker/"
''
