# Stage 1: Build
FROM rust:1.86-bookworm AS builder

WORKDIR /app

# Copy manifests and build deps first (layer caching)
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && echo '' > src/lib.rs
RUN cargo build --release && rm -rf src

# Copy real source and rebuild
COPY . .
RUN touch src/main.rs src/lib.rs && cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/scd-bot /usr/local/bin/scd-bot
COPY --from=builder /app/migrations /app/migrations
COPY --from=builder /app/teammates.txt /app/teammates.txt

WORKDIR /app

CMD ["scd-bot"]
