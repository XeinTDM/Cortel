# Multi-stage build for Cortel
FROM rust:1.81-slim-bullseye AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y pkg-config libssl-dev curl binaryen
RUN rustup target add wasm32-unknown-unknown

# Install tailwind
RUN curl -sLO https://github.com/tailwindlabs/tailwindcss/releases/latest/download/tailwindcss-linux-x64 && \
    chmod +x tailwindcss-linux-x64 && \
    mv tailwindcss-linux-x64 /usr/local/bin/tailwindcss

# Install wasm-bindgen
RUN cargo install wasm-bindgen-cli

WORKDIR /app
COPY . .

# Build the project
# Note: In a real CI we'd cache dependencies
RUN cargo build --release
RUN cargo build --release --lib --target wasm32-unknown-unknown -p cortel-web --no-default-features --features hydrate
RUN wasm-bindgen --target web --no-typescript --out-dir target/site/pkg --out-name cortel-web target/wasm32-unknown-unknown/release/cortel_web.wasm
RUN tailwindcss -i cortel-web/style/main.css -o target/site/pkg/cortel-web.css --minify

# Runtime stage
FROM debian:bullseye-slim
RUN apt-get update && apt-get install -y libssl1.1 ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/cortel-server /app/
COPY --from=builder /app/target/site /app/site
COPY --from=builder /app/cortel-web/assets /app/assets

ENV LEPTOS_SITE_ROOT=site
EXPOSE 3000 25

CMD ["./cortel-server"]
