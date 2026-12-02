# Leptos Spin templates

https://github.com/user-attachments/assets/6596e0f3-80c0-4258-a4e3-f85c41b328b4

Spin templates for bootstrapping [Leptos](https://leptos.dev) applications
that server-render on WASI runtimes and on six cloud platforms, all built
on the [`leptos-wasi-runtime`](https://crates.io/crates/leptos-wasi-runtime)
adapters. Every template scaffolds the same counter application - SSR,
server functions, streaming hydration - so the only real question is
where you want to run.

## Choosing a template

| Template | Platform | Compute shape | State backend | Deploys with |
|---|---|---|---|---|
| `leptos-wasmtime` | Wasmtime / Spin | WASIp3 component | in-memory | `spin up`, `wasmtime serve` |
| `leptos-spin` | Spin | WASIp3 component | Spin key-value | `spin up` |
| `leptos-cloudflare` | Cloudflare Workers | V8 isolate (workerd) | Durable Object | `wrangler deploy` |
| `leptos-aws` | AWS Lambda | native ARM64/x86 binary | DynamoDB | `cargo lambda deploy` |
| `leptos-gcp` | Cloud Run, any container | native Linux binary | Firestore | `docker`, `gcloud run deploy` |
| `leptos-azure` | Azure Container Apps | native Linux binary | Table Storage | `docker`, `az containerapp up` |
| `leptos-netlify` | Netlify Edge | Deno isolate | Upstash Redis | `netlify deploy` |
| `leptos-vercel` | Vercel Edge | V8 isolate | Upstash Redis | `vercel deploy` |

The platform families matter more than the count: the isolate templates
(Cloudflare, Netlify, Vercel) compile the entire application to one wasm
module, the container templates (GCP, Azure) produce one self-contained
native binary whose Dockerfile is the whole deploy artifact, and Lambda
sits in between - native binary, zip packaging. The two WASI-component
templates are the runtime-agnostic baseline the whole family derives from.

## Installation

```bash
spin templates install --git https://github.com/codeitlikemiley/leptos-spin --upgrade
```

`spin new` is only the scaffolder for the cloud templates - the generated
projects build and deploy with each platform's own toolchain, most never
touch Spin again.

## Creating a new project

### WASI component templates

```bash
spin new <project-name> -t leptos-wasmtime   # pure WASIp3, wasmtime or Spin
spin new <project-name> -t leptos-spin       # WASIp3 with the Spin SDK, key-value store
```

Derived from the `counter` and `spin-counter` examples in
[`leptos_wasi`](https://github.com/codeitlikemiley/leptos_wasi). The
generated project runs locally with `spin up` or `wasmtime serve`.

### Cloudflare Workers

```bash
spin new <project-name> -t leptos-cloudflare
```

Streaming SSR inside a Worker with server functions backed by a Durable
Object. Prerequisites: `cargo-leptos`, `worker-build`, `wrangler` 4.x.
Deploys with `wrangler deploy`; validated end-to-end in real production.

### AWS Lambda

```bash
spin new <project-name> -t leptos-aws
```

SSR as a native Rust binary - no wasm at all. Server functions persist
the counter in DynamoDB with atomic increments; static assets embed in
the deployment zip. Prerequisites: `cargo-lambda`, `cargo-leptos`. See
the template README for the DynamoDB table setup and the function-URL vs
API Gateway stage-prefix distinction.

### Google Cloud Run (and other containers)

```bash
spin new <project-name> -t leptos-gcp
```

One self-contained binary on Cloud Run - or any container platform.
Server functions persist the counter in Firestore transactions,
progressive SSR streaming reaches the client, and the Dockerfile is the
whole deploy artifact. Prerequisites: docker, `cargo-leptos`, `gcloud`
for the deploy.

### Azure Container Apps

```bash
spin new <project-name> -t leptos-azure
```

The same container shape as GCP; the interesting half is the backend.
Azure Table Storage has no atomic increment, so the counter runs ETag
optimistic concurrency, and the template carries its own SharedKey-signed
REST client because no maintained first-party Tables crate exists.
Prerequisites: docker, `cargo-leptos`, `az` for the deploy.

### Netlify Edge

```bash
spin new <project-name> -t leptos-netlify
```

The entire application - SSR, server functions, backend - compiled to
one wasm module running in the Netlify Edge isolate (Deno), streaming
through standard Fetch API types. Counter in Upstash Redis with
server-atomic increments. Prerequisites: `cargo-leptos`, `wasm-bindgen`,
deno for local validation, `netlify` CLI for the deploy.

### Vercel Edge

```bash
spin new <project-name> -t leptos-vercel
```

The same one-wasm-module shape as Netlify on Vercel's V8 isolate. The
wasm loads through Vercel's `?module` import contract - the Edge runtime
forbids compiling wasm from bytes at runtime - so read the template
README's building section before changing the packaging. Prerequisites:
`cargo-leptos`, `wasm-bindgen`, `vercel` CLI for the deploy.

## After scaffolding

Each generated project carries its own README covering the build
pipeline, local validation (emulators or runtime-faithful harnesses),
and the deploy commands with the platform-specific caveats already
worked out. The reference implementations these templates derive from
live in [`leptos_wasi/examples`](https://github.com/codeitlikemiley/leptos_wasi/tree/main/examples).
