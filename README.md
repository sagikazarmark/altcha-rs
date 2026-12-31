# altcha-rs

[![CI](https://img.shields.io/github/actions/workflow/status/sagikazarmark/altcha-rs/ci.yaml?style=flat-square&label=CI)](https://github.com/sagikazarmark/altcha-rs/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/altcha-rs/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/altcha-rs)
[![crates.io](https://img.shields.io/crates/v/altcha-server?style=flat-square)](https://crates.io/crates/altcha-server)
[![docs.rs](https://img.shields.io/docsrs/altcha-server?style=flat-square)](https://docs.rs/altcha-server)
[![Rust version](https://img.shields.io/crates/msrv/altcha-server?style=flat-square)](https://crates.io/crates/altcha-server)

**Protect Rust web forms with [ALTCHA](https://altcha.org) v2 proof-of-work.**

Your server issues a signed challenge. The browser solves it while the visitor fills
in the form, and the server accepts the result only once. Use both crates together
or pair either one with an existing ALTCHA v2 integration.

[Live demo](https://altcha-rs-demo.mark-sagikazar.workers.dev/) · [Examples](#examples) · [Server API](https://docs.rs/altcha-server) · [Dioxus API](https://docs.rs/dioxus-altcha)

## Features

- 🔒 **Replay protection** — Record each challenge's signed nonce in your store until it expires.
- 🧩 **Widget compatibility** — Use the official [`altcha`](https://crates.io/crates/altcha) crate's challenges and the same form value as the official widget.
- ⚙️ **Background solving** — Run WebCrypto in Web Workers, with a main-thread fallback when workers can't start.
- 📝 **Dioxus forms** — Solve on page load or wait until the visitor submits the form.
- ☁️ **Cloudflare Workers** — Issue and redeem challenges on a Worker or a native Rust server.

## Crates

| Crate | Description | Version | Documentation |
|---|---|---|---|
| [`altcha-server`](crates/altcha-server/) | Issue challenges and redeem solutions against a `ReplayStore` | [![crates.io](https://img.shields.io/crates/v/altcha-server?style=flat-square)](https://crates.io/crates/altcha-server) | [![docs.rs](https://img.shields.io/docsrs/altcha-server?style=flat-square)](https://docs.rs/altcha-server) |
| [`dioxus-altcha`](crates/dioxus-altcha/) | Add `use_altcha` and `AltchaField` to a Dioxus form | [![crates.io](https://img.shields.io/crates/v/dioxus-altcha?style=flat-square)](https://crates.io/crates/dioxus-altcha) | [![docs.rs](https://img.shields.io/docsrs/dioxus-altcha?style=flat-square)](https://docs.rs/dioxus-altcha) |

## Quick start

Choose [Dioxus Fullstack](#dioxus-fullstack) for server functions or
[Axum](#axum) for a separate HTTP API and a standard form post.
Serve the page over HTTPS or localhost so the browser can use WebCrypto.

### Dioxus Fullstack

Run the [minimal example](demo/examples/fullstack/src/main.rs) with the
[Dioxus 0.7 toolchain](demo/README.md#without-devenv). From the repository root,
start the app with a temporary signing key:

```bash
cd demo/examples/fullstack
ALTCHA_KEY="$(head -c 32 /dev/urandom | base64)" dx serve --fullstack
```

Open the local URL printed by `dx`, enter `Ada`, and select **Join**. You should
see **Welcome, Ada!** Submit again to try a fresh challenge.

The [manifest](demo/examples/fullstack/Cargo.toml) enables `dioxus-altcha` on
both targets and `altcha-server` only on the server. Dioxus generates the client
for each `#[post]` function:

1. `use_altcha(get_challenge)` calls the server function after hydration and
   solves the returned `RawChallenge` in the browser.
2. The submit handler awaits `altcha.solved()` and passes the payload directly
   to `join(name, payload)`. No hidden field is needed.
3. `join` validates the name and calls `Verifier::redeem` with a shared
   `MemoryStore` before returning the greeting. The form calls `altcha.refresh()`
   after every submission because the server may have spent the challenge even
   if the response was lost.

### Axum

This example uses an `axum` 0.8 server and a Dioxus 0.7 web app on the same origin.

#### Server

In the server package, add the challenge handler and form dependencies:

```bash
cargo add altcha-server --features axum
cargo add axum serde --features serde/derive
```

Set `ALTCHA_KEY` to a long, random secret on the server. Merge `routes()?` into
your app's router once at startup so requests share the same `MemoryStore`.
For multiple processes, use a [shared replay store](#security-considerations).

```rust
use altcha_server::{MemoryStore, Verifier, axum::challenge};
use axum::{
    Extension, Form, Router, extract::State, http::StatusCode,
    routing::{get, post},
};
use std::sync::Arc;

#[derive(serde::Deserialize)]
struct JoinForm {
    email: String,
    altcha: String,
}

pub fn routes() -> Result<Router, Box<dyn std::error::Error>> {
    let verifier = Verifier::new(std::env::var("ALTCHA_KEY")?, 5_000)?;
    Ok(Router::new()
        .route("/api/altcha", get(challenge))
        .route("/join", post(join))
        .layer(Extension(Arc::new(MemoryStore::default())))
        .with_state(verifier))
}

async fn join(
    State(verifier): State<Verifier>,
    Extension(store): Extension<Arc<MemoryStore>>,
    Form(form): Form<JoinForm>,
) -> Result<&'static str, StatusCode> {
    if form.email.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    verifier
        .redeem(store.as_ref(), &form.altcha)
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    Ok("Joined")
}
```

#### Browser

In the Dioxus web package, add the client:

```bash
cargo add dioxus-altcha
```

Render `Join {}` on your page:

```rust
use dioxus::prelude::*;
use dioxus_altcha::{AltchaField, fetch_challenge, use_altcha};

#[component]
fn Join() -> Element {
    let altcha = use_altcha(|| fetch_challenge("/api/altcha"));

    rsx! {
        form { method: "post", action: "/join",
            input { name: "email", r#type: "email", required: true }
            AltchaField { altcha }
            button { disabled: altcha.payload().is_none(), "Join" }
        }
    }
}
```

Open the page. **Join** becomes available when the browser solves the challenge.
Enter an email address and submit the form. The hidden `altcha` field travels with
the email, and the server returns `Joined`. Resubmitting the same payload returns
`400 Bad Request`.

## Examples

Start with the [Dioxus Fullstack form](#dioxus-fullstack) for a single-file
example of issuing and redeeming challenges with server functions.

Try the [interactive demo](https://altcha-rs-demo.mark-sagikazar.workers.dev/) or
[run it locally](demo/README.md). Switch between solving on load and on submit,
replay an accepted solution, or measure solve times on your device.

## Documentation

- [Issue challenges without `axum` and handle refusals](crates/altcha-server/README.md)
- [Configure the Dioxus hook and worker script](crates/dioxus-altcha/README.md)
- [Implement a replay store with SQLite on Cloudflare Workers](demo/worker/src/lib.rs)

## Feature flags

### `altcha-server`

| Feature | Default | Description |
|---|:---:|---|
| `axum` | | Serve fresh, uncached challenges with `altcha_server::axum::challenge` |

### `dioxus-altcha`

| Feature | Default | Description |
|---|:---:|---|
| `embed-worker` | ✅ | Start workers from a `blob:` URL. Without it, serve `WORKER_JS` and set `SolveOptions::worker_url`. |
| `native` | | Solve on threads outside the browser. Leave off for LiveView, where the task runs on the server. |

## Platform support

| Platform | Support | Notes |
|---|---|---|
| Native Rust server | Supported | Use `Verifier` directly or the optional `axum` handler. |
| Cloudflare Workers | Supported | `altcha-server` uses JavaScript clocks and randomness on `wasm32-unknown-unknown`. |
| Web (WASM) | Supported | WebCrypto requires HTTPS or localhost. See [worker policies](crates/dioxus-altcha/README.md#solving). |
| Dioxus desktop and mobile | Unverified | The native solver is tested on the host. Enable `native` and supply your own challenge fetcher. |

## Security considerations

Apply rate limits and cheap input checks before calling `Verifier::redeem`.
It checks the challenge signature, expiry and solution, then records
the signed nonce. A successful check proves work, not identity or permission to act.

Keep the signing key private. Share a `ReplayStore` across all servers that accept
the same challenges. It must record each nonce atomically and retain it until expiry.
`MemoryStore` loses its contents on restart. Call `Verifier::forget_expired`
periodically to remove expired entries.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
