# Stage 1: Build
FROM rust:1.92 AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y libpq-dev pkg-config

WORKDIR /usr/src/app
COPY . .

# Build the release binary
RUN cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

# Install ONLY the runtime library needed for Postgres
# Removed the "extra-runtime-dependencies" placeholder
RUN apt-get update && apt-get install -y \
    libpq5 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy the binary from the builder stage
# Adjust the source path if your binary name is different
COPY --from=builder /usr/src/app/target/release/verger_back /usr/local/bin/verger_back

CMD ["verger_back"]