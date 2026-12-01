# Azure Container Apps deploy shape: one self-contained binary.
#
# Stage order matters because of how the assets embed. `cargo leptos
# build` produces the hydration bundle, copies the public assets into
# target/site, and compiles the server binary - which embeds that
# directory at compile time through rust-embed. There is no separate
# server build step, and LEPTOS_OUTPUT_NAME comes from the project's
# .cargo/config.toml on every platform.

FROM rust:slim-bookworm AS builder
# The storage transport chain compiles openssl-sys; the slim builder
# ships neither the headers nor pkg-config. bookworm keeps the builder
# glibc in step with the bookworm runtime below.
RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/* \
    && cargo install cargo-leptos --locked \
    && rustup target add wasm32-unknown-unknown
WORKDIR /app
COPY . .
RUN cargo leptos build --release

FROM debian:bookworm-slim
# openssl-sys links libssl dynamically, and the storage backends are
# HTTPS - both the library and the CA roots must exist in the runtime
# image. distroless/cc carries neither reliably.
RUN apt-get update \
    && apt-get install -y --no-install-recommends libssl3 ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/{{project-name | kebab_case}} /server
USER nobody
ENTRYPOINT ["/server"]
