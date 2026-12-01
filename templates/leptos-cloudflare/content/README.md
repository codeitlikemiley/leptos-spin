# {{project-name}}: Leptos SSR inside a Cloudflare Worker

Streaming server-side rendering, server functions backed by a Durable
Object, and static assets served by the platform - no axum, no JavaScript
server glue of your own. Built on the `workers` adapter of
[`leptos-wasi-runtime`](https://crates.io/crates/leptos-wasi-runtime).

## Prerequisites

- Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- `cargo-leptos` 0.3.x, `worker-build`, and `wrangler` 4.x:

  ```sh
  cargo install cargo-leptos worker-build
  bun install -g wrangler   # or npm install -g wrangler
  ```

- A Cloudflare account (`wrangler login`)

## Run locally

```sh
wrangler dev
```

wrangler runs the `[build]` command in `wrangler.toml` (cargo-leptos for the
browser bundle, worker-build for the worker module) and serves the result
with miniflare. `/` streams the server-rendered counter; the `+1` button
posts to a server function that increments the count inside a local Durable
Object.

## Deploy

```sh
wrangler deploy
```

That is the whole deploy. Durable Objects need no provisioning - the binding
and migration in `wrangler.toml` are the setup - and Workers Static Assets
serves `target/site` without invoking the worker.

SSR wants the Workers paid plan in practice: a free-plan deploy succeeds but
rendering routinely blows the 10 ms CPU budget. Static assets are free and
unlimited either way. Note the migration uses `new_sqlite_classes`: free
plans reject legacy `new_classes` objects (wrangler error 10097), and
SQLite-backed objects are the modern default on every plan.

## Why the count lives in a Durable Object

A counter is the worst fit for Workers KV: eventually consistent, centrally
stored, roughly one write per second per key. A read-modify-write increment
across two KV operations costs ~1.5 s warm and can lose increments to
cross-region cache staleness. The Durable Object is single-threaded and
strongly consistent: one transactional round trip, ~120-140 ms warm, no
lost updates. KV remains right for read-heavy, write-rarely data
(configuration, feature flags).

## How it fits together

- `src/app.rs` - the Leptos app, shared verbatim between the worker and the
  browser. Server functions recover the worker `Env` from context and use it
  to reach the object stub, so no platform types leak into components. The
  increment action returns the authoritative total from inside the object's
  transaction, and the component displays that value directly - the count
  never regresses to a loading state after a click.
- `src/counter_do.rs` - the `#[durable_object]` class. One named object
  ("counter") holds the total; `fetch` dispatches read and increment.
- `src/server.rs` - the worker entrypoint: installs the spawner, builds the
  `leptos_wasi::workers::Handler`, registers server functions, and provides
  `Env` as context.
- `.cargo/config.toml` - the `getrandom_backend="wasm_js"` rustflags required
  on `wasm32-unknown-unknown`. The crate features themselves are already
  unified by `leptos_wasi`'s `workers` feature.

## cargo-leptos and a `--target-dir`-ignoring cargo

Some machines pin a cargo fork that ignores `--target-dir`, which breaks
cargo-leptos' `target/front` layout. If the front build cannot find its
artifacts, create a self-referential symlink once:

```sh
mkdir -p target && ln -sfn . target/front
```

With stock cargo this is unnecessary (and harmless either way, but do not
commit it - `target/` is gitignored).
