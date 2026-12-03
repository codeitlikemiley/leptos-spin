# Minimal Leptos Spin HTTP benchmark

This fixture follows [the Spin SDK template](../../templates/leptos-spin/content/src/server.rs): `#[http_service]`, a WASIp3 spawner, Leptos WASI `Handler` and the Spin HTTP trigger. The manifest pins the template's adapter and SDK versions. See [RESULTS.md](RESULTS.md) for the matched native/Spin/Wasmtime comparison.

The three measured GETs are typed Leptos server functions, so they exercise the template's HTTP conversion, handler dispatch, context and response encoding. `/users/<id>` supplies one URL segment as request context to the fixed-path generated server function. No SSR, hydration, static assets, or KV operations are included.

## Reproduce

From this directory, using `wrk` 4.2.0 and Spin 4.3.0:

```sh
rustup target add wasm32-wasip2
cargo build --locked --release --target wasm32-wasip2
python3 run.py --runtime spin --label 'leptos-spin + Spin' \
    --server /path/to/spin --app spin.toml --wrk /path/to/wrk
```

The default runner pins server/client to CPUs 0–3/4–7 and leaves Spin's own instance management at its defaults. It samples the HTTP trigger's RSS, not the launcher. Adjust the CPU lists for a different host. The raw measurements and logs go to `results/`.
