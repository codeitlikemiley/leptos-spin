# Minimal Leptos Spin HTTP benchmark

This fixture follows [the Spin SDK template](../../templates/leptos-spin/content/src/server.rs): `#[http_service]`, a WASIp3 spawner, Leptos WASI `Handler` and the Spin HTTP trigger. The manifest pins the template's adapter and SDK versions. See [RESULTS.md](RESULTS.md) for the matched native/Spin/Wasmtime comparison.

`/plain`, `/json` and `/users/<id>` are typed Leptos server functions. The path route supplies one URL segment as request context to the fixed-path generated function. `/` renders a minimal SSR page; no hydration, assets, or KV operations are included.

## Reproduce

From this directory, using oha 1.17.0 and Spin 4.3.0:

```sh
rustup target add wasm32-wasip2
cargo build --locked --release --target wasm32-wasip2
cargo build --locked --profile bench-optimized --target wasm32-wasip2
```

Use the companion `leptos_wasi` HTTP benchmark's `matrix.py` with `--spin-fixture "$PWD"` to build a run plan. Then run `python3 run.py --plan /path/to/plan.json --oha /path/to/oha`. The runner pins server/client to CPUs 0–3/4–7 by default and samples the HTTP trigger's RSS, not the launcher. The local `TCP_NODELAY` experiment is optional and is labeled separately from stock Spin.
