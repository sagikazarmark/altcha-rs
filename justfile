set lazy
set default-list
set ignore-comments

# The demo app: `just demo <recipe>`, or `just <recipe>` in demo/.
mod demo

# Run the CI jobs that don't need another toolchain or a browser.
ci: ci-lib demo::ci

# Check the library workspace.
ci-lib: check-workflows fmt check clippy test doc build audit deny

# Build the workspace.
build:
    cargo build --workspace --all-features --locked

# Check formatting.
fmt:
    cargo fmt --all --check

# Check every library feature combination on native and wasm.
check:
    # --all-targets would pull in self dev-dependencies that enable every feature.
    cargo hack check --workspace --feature-powerset --lib --locked
    cargo hack check --workspace --feature-powerset --lib --target wasm32-unknown-unknown --locked

# Check with the minimum supported Rust version: `devenv --profile msrv shell -- just msrv`.
msrv:
    cargo check --workspace --all-features --all-targets --locked
    cargo check --workspace --all-features --all-targets --target wasm32-unknown-unknown --locked

# Run clippy, natively and in the browser.
clippy:
    cargo clippy --workspace --all-targets --all-features --locked -- --deny warnings
    cargo clippy --workspace --all-targets --all-features --target wasm32-unknown-unknown --locked -- --deny warnings

# Run the native test suite.
test:
    cargo test --workspace --all-features --locked

# Run the solver's tests in a browser: set CHROMEDRIVER, GECKODRIVER or SAFARIDRIVER.
[env("CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER", "wasm-bindgen-test-runner")]
test-browser:
    cargo test --package dioxus-altcha --target wasm32-unknown-unknown --test wasm_solve --locked

# Run rustdoc.
[env("RUSTDOCFLAGS", "--deny warnings")]
doc:
    cargo hack doc --workspace --each-feature --no-deps --locked
    cargo doc --package dioxus-altcha --all-features --target wasm32-unknown-unknown --no-deps --locked

# Audit Cargo.lock for vulnerable crates.
audit:
    cargo audit

# Check dependency advisories, bans, licenses and sources.
deny:
    cargo deny --workspace --all-features --locked check

# Validate GitHub Actions workflows.
check-workflows:
    actionlint .github/workflows/*.yaml
