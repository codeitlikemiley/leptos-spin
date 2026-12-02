# {{project-name}}: Leptos SSR in a Vercel Edge Function

The [`leptos_wasi`](https://crates.io/crates/leptos-wasi-runtime) `edge`
adapter end to end: the entire application - SSR, server functions, the
counter backend - compiles to **one wasm module** running inside the
isolate, speaking the standard Fetch API. No compatibility shim, no
vendor crate: Vercel Edge is a standards-based V8 isolate, so the export signature
*is* the contract.

## How the edge targets differ

- **Everything is wasm here.** Unlike the native-binary platforms, the
  server side compiles to `wasm32-unknown-unknown` and runs single-threaded
  on the isolate's microtask queue - the same execution model as the
  Cloudflare adapter, without the `worker` crate.
- **Bodies stream in both directions.** Request bodies flow through the
  shared ingest with the size policy and read deadline applied while bytes
  arrive; rendered responses leave as a `ReadableStream` through
  `wasm-streams`, so progressive SSR flushing reaches the client.
- **Non-Send JavaScript values are sound anyway.** reqwest's wasm backend
  holds JS objects across awaits; server functions must produce `Send`
  futures. `SendWrapper` witnesses that inside an isolate nothing crosses
  threads because no second thread exists - the same invariant the
  `worker` crate relies on.
- **`LEPTOS_OUTPUT_NAME` is compile-time env.** wasm has no runtime
  environment, so leptos bakes the output name into the binary when the
  wasm is built. The project's `.cargo/config.toml` supplies it, so the
  baked name always matches the scaffold - no per-command shell wiring.

## The backend

Upstash Redis over REST - the canonical Netlify/Vercel pairing. `INCR` is
atomic on the server by Redis's single-threaded command execution, so the
counter needs neither transactions nor ETag retries: one roundtrip returns
the authoritative total, the same contract every platform in this series
has. `std::env` is empty on wasm, so the configuration reaches
`process.env` through JavaScript reflection - honest about its target,
since the Vercel edge runtime polyfills it.

## Building

```sh
# Hydration bundle + static assets into target/site
cargo leptos build

# The edge server module itself. cargo leptos build does not produce it:
# it builds the browser hydration wasm and (for binary targets) a native
# server, while the edge target is wasm with the ssr feature. This step is
# required before wasm-bindgen has an artifact to work with.
cargo build --lib --features ssr \
  --target wasm32-unknown-unknown --profile wasm-release

# wasm-bindgen glue into api/pkg - committed edge.js imports from there
wasm-bindgen target/wasm32-unknown-unknown/wasm-release/{{project-name | snake_case}}.wasm \
  --out-dir api/pkg --target web
```

`api/edge.js` is committed source, not generated. It matters because of
**how Vercel loads wasm in production**: the Edge runtime disables
compiling wasm from bytes at runtime (`WebAssembly.compile` and
`WebAssembly.instantiate` of a buffer are not available in the isolate).
The entrypoint therefore imports the binary with the `?module` suffix -
the platform contract under which Vercel's build pipeline pre-compiles
the wasm and the import yields a `WebAssembly.Module`, which the
initializer only *instantiates*: the glue's compile path is never taken.
`api/edge.js` uses the async initializer rather than `initSync` on
purpose - `initSync` branches on `instanceof WebAssembly.Module`, which
misclassifies module objects carried across the dev runtime's realm
boundary. The Upstash
variables are discovered by Vercel's static analysis only when referenced
in JavaScript - the wasm module cannot declare them - so set
`UPSTASH_REDIS_REST_URL` and `UPSTASH_REDIS_REST_TOKEN` explicitly in the
project environment.

## Local validation

A caveat first, because it shapes what local validation can prove: the
`edge-runtime` npm package is the same V8 isolate implementation Vercel
ships, but it does **not** enforce the production prohibition on
byte-compilation, and `?module` is a build-pipeline feature no local
runner evaluates. The production loading contract is therefore only
verifiable in a real deployment (`vercel dev` processes `?module` the
same way; `vercel deploy` is the full proof).

What local validation *can* prove is the wasm module itself - SSR
correctness, streaming, server-function roundtrips - by embedding the
bytes across the isolate boundary, which is legal in the harness. The
reference example in the `leptos_wasi` repository ships that harness
(`examples/vercel-counter`): validated there were SSR 200 with correct
hydration references, increments distinct and sequential through the wasm
module against the Upstash REST shape, and streaming SSR carrying both
fallback and resolution.

## Deploying

`vercel.json` routes everything except `/pkg/*` through the edge
function while the CDN serves `target/site` directly. Set the two
Upstash variables in the Vercel environment and `vercel deploy`.
