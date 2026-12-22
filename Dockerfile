# Build stage
FROM rust:1.100.1-trixie AS builder

WORKDIR /app

# Copy dependency manifests
COPY Cargo.toml Cargo.lock ./

# Compile dependencies separately
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release --locked

# Delete the dummy source code
RUN rm -rf ./src

# Copy source code
COPY src ./src

# Compile optimized executable
RUN touch src/main.rs && cargo build --release --locked

# Runtime stage
FROM debian:trixie-slim AS runtime

WORKDIR /app

# Install CA certificates for HTTPS connections
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create an unprivileged user
RUN useradd --system --no-create-home --shell /usr/sbin/nologin ocean

# Copy compiled executable
COPY --from=builder /app/target/release/ocean-rust ./ocean-rust

USER ocean

CMD ["./ocean-rust"]
