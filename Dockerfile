# Stage 1: Build the Rust application
FROM rust:latest as builder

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

# Expose the port the server runs on
EXPOSE 3000

# Run the application
CMD ["strava_increment"]
