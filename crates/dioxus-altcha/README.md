# dioxus-altcha

[![crates.io](https://img.shields.io/crates/v/dioxus-altcha?style=flat-square)](https://crates.io/crates/dioxus-altcha)
[![docs.rs](https://img.shields.io/docsrs/dioxus-altcha?style=flat-square)](https://docs.rs/dioxus-altcha)
[![Rust version](https://img.shields.io/crates/msrv/dioxus-altcha?style=flat-square)](https://crates.io/crates/dioxus-altcha)

**Solve [ALTCHA](https://altcha.org) v2 challenges in Web Workers and submit the result with a [Dioxus](https://dioxuslabs.com) form.**

Part of [altcha-rs](https://github.com/sagikazarmark/altcha-rs). The `use_altcha`
hook fetches and solves a challenge. `AltchaField` posts the same hidden field
as the official widget.

## Quick start

Start with a Dioxus 0.7 web app served over HTTPS or localhost for WebCrypto.
For [Dioxus Fullstack](https://github.com/sagikazarmark/altcha-rs#dioxus-fullstack),
pass a server function directly to `use_altcha`. On submit, pass the payload
returned by `altcha.solved().await` to a second server function.

For a standard form post, return a fresh signed challenge as JSON from `GET /api/altcha`
and verify the `altcha` field at `POST /join`. See the
[server setup](https://github.com/sagikazarmark/altcha-rs#server) for `axum`.

```bash
cargo add dioxus-altcha
```

Add this component to your page and render `Join {}`:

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

When the page opens, the hook starts solving. **Join** becomes available once
the hidden `altcha` input contains the solution. Enter an email address and
submit to send both fields to `/join`.

## Examples

Try [solving on submit](https://altcha-rs-demo.mark-sagikazar.workers.dev/) or
[loading the worker from your own server](https://altcha-rs-demo.mark-sagikazar.workers.dev/strict).
See the [demo source and local setup](https://github.com/sagikazarmark/altcha-rs/tree/main/demo).

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `embed-worker` | ✅ | Embed the solver in WASM and start workers from a `blob:` URL. Without it, serve `WORKER_JS` and set `SolveOptions::worker_url`. |
| `native` | | Solve on threads outside the browser for desktop and mobile. Leave off for LiveView, where the hook runs on the server. |

## Platform support

`fetch_challenge` uses the browser's Fetch API. On native targets, supply your
own fetcher, such as a server function. Without `native`, `solve` returns
`SolveError::UnsupportedTarget` outside the browser.

## Compatibility

The solver supports PBKDF2 with SHA-256, SHA-384 or SHA-512, and the same hashes
with iteration. Iterated SHA is slow above `cost` 1. `SCRYPT` and `ARGON2ID`
are unsupported. `RawChallenge` preserves the original JSON, including fields
the client doesn't recognize, so the signature survives a round trip.

## Solving

The default worker count follows the device's reported hardware concurrency,
up to four workers. Chromium runs PBKDF2 on one thread across workers, so
extra workers may not help. [Benchmark your device](https://altcha-rs-demo.mark-sagikazar.workers.dev/bench)
before changing `SolveOptions::workers`.

The embedded worker needs a Content Security Policy (CSP) that allows
`worker-src blob:`. If no worker can start, the solver loads a `<script>` from
the same URL and yields to the page while solving. If your policy also
blocks `blob:` scripts, serve `WORKER_JS` at a same-origin URL allowed by
both `worker-src` and `script-src`, and set `SolveOptions::worker_url` to it.

## The hook

`use_altcha_with_options` renders `Idle` first so server rendering and browser
hydration match. Choose when to solve with `AltchaOptions::auto`:

- `Auto::OnMount` starts immediately and replaces an expiring solution.
- `Auto::Off` waits for `start()` or `solved().await` in your submit handler.

If the form stays mounted after submission, call `refresh()` to discard the
spent challenge. Restoring a page from the back/forward cache also refreshes it.
Refresh starts a new solve in `OnMount` mode and returns to `Idle` in `Off` mode.

## Security considerations

Treat the posted field as untrusted. `decode_payload` only decodes it.
Use [`altcha-server`](https://crates.io/crates/altcha-server) to verify and redeem
it once, or verify the signature, expiry and solution with the re-exported
`altcha` crate and atomically record the signed nonce until expiry.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
