# Stage 1: Build the Rust application
FROM rust:latest AS builder

WORKDIR /app

# Copy manifest files first for better caching
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src

# Build the release binary
RUN cargo build --release

# Stage 2: Create minimal runtime image
FROM debian:bookworm-slim

# Install CA certificates for HTTPS requests to Strava API
RUN apt-get update && \
    apt-get install -y ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Copy the compiled binary from builder stage
COPY --from=builder /app/target/release/strava_increment /usr/local/bin/strava_increment

# Environment variables (optional, can be set at runtime):
# - PORT: Port to listen on (default: 8080)
# - STRAVA_REFRESH_TOKEN: Strava OAuth refresh token (default: "")
# - STRAVA_CLIENT_TOKEN: Strava OAuth client secret (default: "")

# Expose the default port (can be overridden with PORT env var)
EXPOSE 8080

# Run the application
CMD ["strava_increment"]
