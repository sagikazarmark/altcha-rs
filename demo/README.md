# altcha-rs demo

**Submit a Dioxus form with [altcha-rs](../README.md) and see why the same solution can't be used twice.**

Watch the browser solve a challenge, change the difficulty, and compare solving
on page load with solving on submit. You don't need an account or API key.

[Live demo](https://altcha-rs-demo.mark-sagikazar.workers.dev/) · [Project](../README.md) · [Server API](https://docs.rs/altcha-server) · [Dioxus API](https://docs.rs/dioxus-altcha)

## Try it

1. Open the [form](https://altcha-rs-demo.mark-sagikazar.workers.dev/) and wait for **Solved** next to **Join**.
2. Enter `Ada` under **Name** and select **Join**. The server lets Ada in and shows the solution counter.
3. Under **Attacks**, select **Replay it**. The server refuses the same solution because it was already used.
4. Select **on submit** and enter a name again. The status stays at **Not solved yet** until you select **Join**.

## Examples

For a smaller starting point, [run the Dioxus Fullstack example](../README.md#dioxus-fullstack).
Its [single source file](examples/fullstack/src/main.rs) contains the form and both server functions.

| Example | What to try | Source |
|---|---|---|
| [Demo](https://altcha-rs-demo.mark-sagikazar.workers.dev/) | Increase **Difficulty** and compare solve times across several challenges. | [Form and settings](src/demo.rs) |
| [Strict CSP](https://altcha-rs-demo.mark-sagikazar.workers.dev/strict) | Select **Use the embedded worker anyway**. The browser blocks the worker, but the page still solves the challenge. | [Worker selection](src/demo.rs) · [Response headers](src/main.rs) |
| [Bench](https://altcha-rs-demo.mark-sagikazar.workers.dev/bench?costs=1000,5000&workers=1,2,4&runs=30) | Keep the tab visible until `done`. Compare median and p95 solve times across worker counts and against Rust in WASM. | [Benchmark](src/bench.rs) |

## Run locally

With [devenv](https://devenv.sh/getting-started/), run this from the repository root:

```bash
devenv up demo:serve
```

Open the address printed by `dx` (usually <http://127.0.0.1:8080>). The form
should reach **Solved**. To choose a port and get optimized benchmark results,
use `devenv shell -- just demo serve --release --port 8081` instead.

### Without devenv

Install Rust 1.92 or newer with [rustup](https://rustup.rs/). The Dioxus CLI
version must match `dioxus` in [the demo lockfile](Cargo.lock). From the
repository root:

```bash
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.10 --locked
cd demo
dx serve --fullstack \
  @client --platform web --no-default-features --features fullstack-web \
  @server --platform server --no-default-features --features server
```

### Cloudflare Worker

To try the hosted architecture locally, run `devenv shell` at the repository
root, then start the Worker and static web app:

```bash
cd demo
npm ci --ignore-scripts
just build
npm exec -- cf dev
```

Open the local URL printed by the Cloudflare CLI. The Worker creates its own
signing key and SQLite tables.

## Configuration

| Variable | Required | Description |
|---|:---:|---|
| `ALTCHA_DEMO_KEY` | No | Native server only. Supply a random, server-only signing key to keep challenges valid across restarts. Otherwise the server generates a fresh key. |

Set the variable in the repository root's `.env` before starting devenv
(see [`.env.dist`](../.env.dist)), or export it before running `dx` directly.
The native server reads it on first use. Its in-memory replay store resets on
restart even when the key stays the same.

## How it works

1. The [Dioxus client](src/server.rs) posts the chosen cost to `/api/challenge`.
   Both servers [issue a signed challenge](src/backend.rs) that expires after five minutes.
2. The browser solves it in Web Workers. On `/strict`, `worker-src 'self'` allows
   `/altcha-worker.js` instead of the default `blob:` worker. This policy restricts
   workers only. A restrictive `script-src` can also block the embedded fallback.
3. The form posts the name and solution to `/api/join`. The native server records
   each nonce in `MemoryStore`. The [Cloudflare Worker](worker/src/lib.rs) uses one
   Durable Object with a SQLite primary key on the nonce, so concurrent submissions
   can't redeem it twice.

## Troubleshooting

| Problem | Solution |
|---|---|
| Solving fails on a phone over a local network | WebCrypto needs HTTPS or localhost. Use the hosted demo or an HTTPS tunnel to the local server. |
| The Rust comparison on **Bench** is unusually slow | Run `dx serve` with `--release`. The benchmark runs entirely on your device, including verification. |

## Limitations

**Join** demonstrates verification without creating an account. The demo lets
visitors choose a cost and shows detailed refusal reasons. In your own app,
set the cost on the server and give visitors a generic retry message.
