# Leptos WASI and Spin: matched HTTP benchmark

## Corrected oha pilot

The original `wrk`/WASIp3 data below are **superseded**. In the follow-up a
single 5-second plaintext probe at 64 keep-alive connections, after a
2-second warmup, gave:

| Spin 4.3.0 configuration | Requests/s | p50 (ms) |
|---|---:|---:|
| `leptos-spin` March preview 3 RC, stock | 1,548 | 41.014 |
| `leptos-spin` March preview 3 RC, local TCP_NODELAY | 4,862 | 13.111 |
| `leptos_wasi` final preview 3, stock | 1,565 | 41.008 |
| `leptos_wasi` final preview 3, local TCP_NODELAY | 18,320 | 3.540 |
| `leptos_wasi` preview 2, stock | 10,969 | 5.723 |

These are all optimized guests with Spin's default Wasmtime cache, and all
returned only HTTP 200 with no oha errors. Switching to oha alone did not
remove the ~41 ms stall. The same guest and stock Spin executable with
TCP_NODELAY set on accepted sockets substantially reduced it. The shim is
local instrumentation; it is not shipped with Spin. The March RC and final
ABI guests differ in library and SDK versions as well, so their throughput
does not isolate the effect of the ABI. The
[companion WASI benchmark](https://github.com/codeitlikemiley/leptos_wasi/tree/devin/wasi-benchmark/benchmarks/http-parity)
contains the method and Wasmtime build tuning. The complete measurements
from the short pilot are also in [reference-pilot.csv](reference-pilot.csv).

## Partial parity results

The full matrix uses 25 seconds of concurrent warmup, 15-second timed windows, and three planned alternating runs. Preview 2 Spin is stock; both Preview 3 Spin rows use the local TCP_NODELAY experiment. See the companion WASI benchmark for the exact flags and RSS measurement scope.

**Partial: matrix stopped at 102/174 timed samples.** Only completed, validated runs are included in [reference-oha-partial.csv](reference-oha-partial.csv). Each cell is requests/s / p50 ms / p99 ms / peak RSS MiB **(n = completed runs)**. A dash means not measured or not implemented. Cells with one sample are not replicated; the uneven completion and missing third round prevent treating this as the planned full comparison.

#### 20 connections

| Stack | Plaintext | JSON | Path parameter | SSR |
|---|---:|---:|---:|---:|
| Ruvel | 329,683 / 0.055 / 0.174 / 6.8 (n=2) | 321,203 / 0.056 / 0.179 / 6.8 (n=2) | 311,870 / 0.057 / 0.187 / 6.9 (n=2) | — |
| Laravel Rust | 153,773 / 0.126 / 0.245 / 19.0 (n=2) | 152,561 / 0.126 / 0.254 / 19.1 (n=2) | 147,727 / 0.132 / 0.240 / 19.1 (n=2) | — |
| ntex | 338,137 / 0.054 / 0.105 / 9.5 (n=2) | 327,883 / 0.054 / 0.103 / 9.5 (n=2) | 345,096 / 0.053 / 0.097 / 9.6 (n=2) | — |
| leptos_wasi + Wasmtime P2 tuned | 47,230 / 0.416 / 0.844 / 26.8 (n=2) | 50,218 / 0.391 / 0.798 / 26.5 (n=2) | 62,575 / 0.313 / 0.635 / 26.8 (n=2) | 38,061 / 0.523 / 0.979 / 26.9 (n=2) |
| leptos_wasi + Wasmtime P3 | 28,604 / 0.670 / 1.393 / 29.6 (n=2) | 27,526 / 0.689 / 1.491 / 30.1 (n=2) | 28,241 / 0.694 / 1.476 / 30.3 (n=2) | 21,423 / 0.891 / 1.816 / 30.6 (n=2) |
| leptos_wasi + Spin P2 default | 9,722 / 1.673 / 4.265 / 54.9 (n=2) | 9,891 / 1.666 / 3.827 / 55.1 (n=2) | 9,943 / 1.967 / 3.742 / 55.1 (n=2) | 9,047 / 1.486 / 41.964 / 55.2 (n=2) |
| leptos_wasi + Spin final P3 TCP_NODELAY experiment | 17,009 / 1.131 / 2.247 / 85.4 (n=2) | 16,892 / 1.142 / 2.238 / 85.7 (n=2) | 16,872 / 1.160 / 2.476 / 89.3 (n=2) | 12,169 / 1.599 / 3.157 / 89.4 (n=2) |
| leptos-spin + Spin March RC TCP_NODELAY experiment | 4,549 / 4.609 / 8.385 / 115.2 (n=2) | 4,603 / 4.467 / 8.289 / 117.8 (n=2) | 4,451 / 4.364 / 8.878 / 120.5 (n=2) | 3,448 / 5.833 / 11.270 / 127.6 (n=2) |

#### 64 connections

| Stack | Plaintext | JSON | Path parameter | SSR |
|---|---:|---:|---:|---:|
| Ruvel | 281,020 / 0.210 / 0.540 / 7.1 (n=1) | 316,794 / 0.180 / 0.502 / 7.2 (n=1) | 366,806 / 0.163 / 0.380 / 7.3 (n=1) | — |
| Laravel Rust | 133,309 / 0.478 / 0.974 / 19.7 (n=2) | 134,366 / 0.461 / 0.996 / 20.3 (n=2) | 127,200 / 0.503 / 1.014 / 20.5 (n=2) | — |
| ntex | 338,104 / 0.192 / 0.296 / 10.7 (n=2) | 326,900 / 0.185 / 0.321 / 10.9 (n=2) | 342,471 / 0.185 / 0.305 / 10.9 (n=2) | — |
| leptos_wasi + Wasmtime P2 tuned | 49,074 / 1.290 / 2.874 / 32.8 (n=2) | 49,649 / 1.271 / 2.792 / 35.6 (n=2) | 60,837 / 1.048 / 2.243 / 35.6 (n=2) | 34,078 / 1.868 / 4.220 / 34.7 (n=2) |
| leptos_wasi + Wasmtime P3 | 28,334 / 2.271 / 4.359 / 37.4 (n=2) | 24,988 / 2.578 / 5.098 / 38.8 (n=2) | 30,976 / 2.069 / 4.410 / 39.9 (n=2) | 19,614 / 3.301 / 7.615 / 39.6 (n=2) |
| leptos_wasi + Spin P2 default | 8,984 / 7.095 / 13.794 / 56.7 (n=2) | 8,087 / 7.782 / 14.717 / 57.0 (n=1) | 8,142 / 7.751 / 14.697 / 57.1 (n=1) | 7,368 / 8.485 / 16.428 / 57.2 (n=1) |
| leptos_wasi + Spin final P3 TCP_NODELAY experiment | 17,885 / 3.582 / 6.569 / 125.5 (n=1) | 13,097 / 4.898 / 9.018 / 131.7 (n=1) | 14,107 / 4.527 / 8.910 / 140.9 (n=1) | 11,235 / 5.646 / 10.665 / 142.2 (n=1) |
| leptos-spin + Spin March RC TCP_NODELAY experiment | 3,213 / 19.812 / 35.633 / 264.4 (n=1) | 3,185 / 19.890 / 35.900 / 273.3 (n=1) | 4,168 / 14.783 / 32.099 / 289.4 (n=1) | 3,699 / 17.230 / 31.254 / 314.0 (n=1) |

## Superseded wrk results (archive)

Median of three release-mode runs per endpoint. Latencies are milliseconds; RSS is sampled peak resident size in MiB. The native rows are from the previous benchmark on this machine, not reruns.

| Endpoint | Stack | Requests/s | p50 (ms) | p99 (ms) | Peak RSS (MiB) |
|---|---|---:|---:|---:|---:|
| `/plain` | ntex | 465,678 | 0.129 | 0.181 | 10.5 |
| `/plain` | Ruvel | 409,464 | 0.146 | 0.441 | 7.2 |
| `/plain` | Laravel Rust | 167,470 | 0.376 | 0.680 | 20.0 |
| `/plain` | leptos_wasi + Wasmtime | 31,594 | 2.010 | 3.760 | 33.8 |
| `/plain` | leptos_wasi + Spin (final WASIp3) | 1,560 | 41.010 | 42.420 | 89.8 |
| `/plain` | leptos-spin + Spin (March RC) | 1,539 | 41.110 | 43.980 | 143.7 |
| `/json` | ntex | 466,091 | 0.129 | 0.191 | 10.6 |
| `/json` | Ruvel | 415,769 | 0.144 | 0.279 | 7.2 |
| `/json` | Laravel Rust | 166,999 | 0.377 | 0.677 | 20.4 |
| `/json` | leptos_wasi + Wasmtime | 31,744 | 2.010 | 3.700 | 34.8 |
| `/json` | leptos_wasi + Spin (final WASIp3) | 1,565 | 41.000 | 42.270 | 97.2 |
| `/json` | leptos-spin + Spin (March RC) | 1,537 | 41.140 | 44.000 | 156.4 |
| `/users/12345` | ntex | 456,695 | 0.130 | 0.195 | 10.7 |
| `/users/12345` | Ruvel | 409,286 | 0.148 | 0.279 | 7.3 |
| `/users/12345` | Laravel Rust | 155,966 | 0.405 | 0.726 | 20.8 |
| `/users/12345` | leptos_wasi + Wasmtime | 31,407 | 2.030 | 3.730 | 34.6 |
| `/users/12345` | leptos_wasi + Spin (final WASIp3) | 1,561 | 41.000 | 42.210 | 97.5 |
| `/users/12345` | leptos-spin + Spin (March RC) | 1,536 | 41.120 | 43.150 | 172.4 |

A same-session Ruvel plaintext sanity run returned 403,189 req/s (p50 0.146 ms, p99 0.504 ms, 7.1 MiB), 1.5% below its earlier median. The previous native-only SQLite lookup results were Laravel Rust 21,746, Ruvel 15,043, and ntex 11,324 req/s; there is no equivalent SQLite fixture in the Leptos runs.

## What the measurements show

- Wasmtime was about 20× faster than Spin **for the identical final-WASIp3 binary**. The final-WASIp3 and template-RC Spin guests both land near 1.55k req/s and 41 ms p50. Updating the ABI alone did not remove that latency under this load.
- The Spin loopback HTTP/1.1 path shows a delayed-ACK interaction. [Spin 4.3.0 hands the accepted TCP stream to Hyper without setting TCP_NODELAY](https://github.com/spinframework/spin/blob/83b512fdf5a11783fde1d8546117b672fe9dd46e/crates/trigger-http/src/server.rs#L287-L293), whereas [Wasmtime 50.0.0 sets it](https://github.com/bytecodealliance/wasmtime/blob/v50.0.0/src/commands/serve.rs#L1540-L1547). With the identical final-WASIp3 guest on Spin, a separate persistent-connection plaintext probe (36 serial requests per setting, first sample discarded) measured 41.717 ms median response read with default client ACK behavior, 0.324 ms with Linux `TCP_QUICKACK` set before each read, then 41.003 ms with default behavior on a fresh connection. This was a diagnostic, not a tuned benchmark or a direct measurement of guest execution time.
- The template guest exports `wasi:http/handler@0.3.0-rc-2026-03-15`. Spin [dispatches that ABI through its compatibility executor](https://github.com/spinframework/spin/blob/83b512fdf5a11783fde1d8546117b672fe9dd46e/crates/trigger-http/src/server.rs#L418-L438), which [instantiates the guest per request](https://github.com/spinframework/spin/blob/83b512fdf5a11783fde1d8546117b672fe9dd46e/crates/trigger-http/src/wasi.rs#L72-L80). The final-WASIp3 Spin guest uses the reuse path. Its lower measured process RSS is a useful signal, but the builds also differ in SDK and adapter versions, so this does not isolate the memory cost of instantiation.
- First follow-up: test the same Spin binary/guest with server-side `TCP_NODELAY` and rerun the matched load; then measure the cost of instance reuse and run a representative SSR workload. These results do not rank browser rendering, application performance, production deployment, or framework internals in isolation.

## Method and inputs

- Ubuntu 22.04.5 LTS, Linux 6.8.0-1060-aws, x86_64 Intel Xeon Platinum 8259CL @ 2.50 GHz, 8 vCPUs, 31 GiB RAM, no cgroup CPU quota. Server CPUs 0–3, client CPUs 4–7; `TOKIO_WORKER_THREADS=4` for the new runs.
- Plain HTTP/1.1 keep-alive on loopback, no TLS, reverse proxy, compression, or pipelining. `wrk` 4.2.0, 4 client threads, 64 connections, 2 s warmup, 5 s timed, 2 s client timeout, one server at a time. No per-request info logging for the Leptos runs (`RUST_LOG=warn`). Before each round checked HTTP 200, response body and content type on all three endpoints and on a second path ID. All 27 Leptos timed runs plus the Ruvel sanity run completed without reported client socket errors, timeouts, or non-2xx/3xx responses.
- `/plain` returns `Hello, World!`; `/json` serializes `{"message":"Hello, World!"}`; `/users/<id>` returns the matched segment. The fixtures invoke typed server functions; the path wrapper passes the segment in request context. No SSR, hydration, assets, or database. The native apps use their own normal handlers.
- RSS is sampled every 250 ms during each timed run and reported as the median of per-run peaks. For Wasmtime it is the `wasmtime serve` process; for Spin it is the HTTP trigger child only (launcher excluded); native benchmarks sample the application process. These are process RSS numbers, not a whole-process-tree total or live heap measurement.
- Wasmtime 50.0.0 (`ebe5e8df1`): `-S cli=y --max-instance-reuse-count 128 --max-instance-concurrent-reuse-count 16` for final WASIp3. Spin 4.3.0 (`83b512f`): default trigger settings (128 lifetime/16 concurrent reuse for final WASIp3 only). Both fixtures compile to `wasm32-wasip2`; the guest exports, not the Rust target name, determine the HTTP ABI.

| Stack | Source revision and build |
|---|---|
| leptos_wasi | `71816db2910c102bb47c061c2858b2a3bdcdc5a9`; local `leptos-wasi-runtime` 0.5.5, `wasip3` 0.9.0, Rust 1.99.0; same component on both hosts |
| leptos-spin | `64e371d235318cc53770e262970033a809a82f3a`; template's `leptos_wasi` 0.3.1, `spin-sdk` 6.0.0 and `wasip3` 0.6.0, Rust 1.100.0 |
| Ruvel | 0.19.1, `07f245d985645942c196e669962ede5101b2b42a`, Rust 1.100.0 |
| Laravel Rust | 0.1.5, `8e5cd9b7918d1bc53e1bda85065f3d4a66903118`, Rust 1.100.0 |
| ntex | 4.12.0, `ed233d9b2be20c22e02f4671e856b3b564d9b448`, Rust 1.100.0 |

See [README.md](README.md) for commands and [reference-results.csv](reference-results.csv) for per-run Leptos measurements and the one Ruvel sanity measurement. The prior native figures come from the Ruvel parity benchmark at `4562b0afaa9bf9ed14cc8391dfb1e4876aefc53f`.
