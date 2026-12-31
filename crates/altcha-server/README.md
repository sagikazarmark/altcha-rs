# altcha-server

[![crates.io](https://img.shields.io/crates/v/altcha-server?style=flat-square)](https://crates.io/crates/altcha-server)
[![docs.rs](https://img.shields.io/docsrs/altcha-server?style=flat-square)](https://docs.rs/altcha-server)
[![Rust version](https://img.shields.io/crates/msrv/altcha-server?style=flat-square)](https://crates.io/crates/altcha-server)

**Issue signed [ALTCHA](https://altcha.org) v2 challenges and accept each challenge only once.**

Part of [altcha-rs](https://github.com/sagikazarmark/altcha-rs). Use the official
widget or [`dioxus-altcha`](https://crates.io/crates/dioxus-altcha) in the browser.
Both post the same `altcha` form field.

## Quick start

Try a complete round trip in a Rust binary. This example uses the re-exported
[`altcha`](https://crates.io/crates/altcha) crate to play the browser's part and
Tokio to run the async store calls.

```bash
cargo add altcha-server tokio --features tokio/macros,tokio/rt
```

In `src/main.rs`, issue a low-cost challenge for the local test and try to
redeem the solution twice:

```rust
use altcha_server::{MemoryStore, RedeemError, Refusal, Verifier, altcha, encode};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let verifier = Verifier::new(std::env::var("ALTCHA_KEY")?, 1)?;
    let store = MemoryStore::default();
    let challenge = verifier.challenge()?;

    // In a web app, send the challenge as JSON and let the browser do this work.
    let solution = altcha::solve_challenge(altcha::SolveChallengeOptions::new(&challenge))?
        .ok_or("no solution found")?;
    let posted = encode(&altcha::Payload { challenge, solution });

    verifier.redeem(&store, &posted).await?;
    assert!(matches!(
        verifier.redeem(&store, &posted).await,
        Err(RedeemError::Refused(Refusal::Replayed))
    ));
    println!("Accepted once, replay refused");
    Ok(())
}
```

Generate a temporary signing key with OpenSSL and run the example:

```bash
ALTCHA_KEY="$(openssl rand -hex 32)" cargo run
```

You should see `Accepted once, replay refused`. In your server, keep the key
secret and reuse the store across requests. Run `verifier.forget_expired(&store).await?`
periodically to reclaim space.

## Examples

- [Issue and redeem challenges with Dioxus Fullstack server functions](https://github.com/sagikazarmark/altcha-rs#dioxus-fullstack)
- [Mount a challenge endpoint and handle form submissions with `axum`](https://github.com/sagikazarmark/altcha-rs#axum)
- [Store nonces in SQLite on Cloudflare Workers](https://github.com/sagikazarmark/altcha-rs/blob/main/demo/worker/src/lib.rs)

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `axum` | | Add `altcha_server::axum::challenge`, a `GET` handler that returns fresh JSON with `Cache-Control: no-store`. |

## Platform support

Use the same `Verifier` on native servers and Cloudflare Workers. On
`wasm32-unknown-unknown`, the crate reads `Date.now()` and enables `altcha`'s
`js` feature for JavaScript clocks and `crypto.getRandomValues()`.

## Challenge settings

`Verifier::new(key, cost)` uses `PBKDF2/SHA-256`, a `00` key prefix and a
20-minute lifetime. Adjust these with `algorithm`, `key_prefix` and `ttl_secs`.
The default prefix takes about 256 attempts on average. `cost` sets the iterations
per attempt when issuing a challenge. Redemption uses the cost signed into it.

## Redeeming

`Verifier::redeem` decodes the form field, checks the signature, expiry and
solution, then records the challenge's signed nonce in your `ReplayStore`.
Different solutions to the same challenge share that nonce. A challenge without
an expiry is refused because the store could never safely forget it.

`RedeemError::Refused` identifies a failed check, while `RedeemError::Store`
reports a storage failure. Keep the details in server logs and ask the visitor
to try again with a fresh challenge.

## Security considerations

- Apply rate limits and cheap validation first. Verification costs a key derivation,
  and success spends the challenge even if your handler later rejects the request.
- Use `MemoryStore` only within one process. It forgets all redemptions on restart.
  For multiple servers or persistent keys, share a durable store.
- Implement [`ReplayStore`](https://docs.rs/altcha-server/latest/altcha_server/trait.ReplayStore.html)
  with an atomic insert, such as a unique database key on the nonce. Return
  `Ok(false)` for duplicates and delete only expired entries in `forget_expired`.
  The trait permits non-`Send` futures; `Verifier::redeem` can be `Send` when the store supports it.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
