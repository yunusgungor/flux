# Flux Task Runner - Docker Deployment
# Multi-stage build for minimal image size

# Stage 1: Build
FROM rust:1.75-slim AS builder

WORKDIR /app

# Dependencies önce kopyala (cache optimization)
COPY Cargo.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release 2>&1 | tail -5 && rm -rf src

# Source kodu kopyala
COPY src ./src
RUN touch src/main.rs
RUN cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

# Gerekli paketler
RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    git \
    && rm -rf /var/lib/apt/lists/*

# Flux binary
COPY --from=builder /app/target/release/flux-core /usr/local/bin/flux

# Varsayılan workspace
WORKDIR /workspace

# Entrypoint
ENTRYPOINT ["flux"]
CMD ["help"]
