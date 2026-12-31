# Syntax: docker/dockerfile:1
# Same Debian release as the image below, otherwise the binary asks for a newer glibc.
FROM rust:1-slim-bookworm AS builder

WORKDIR /usr/src/repomd
COPY . .
RUN cargo build --locked --release --bin repomd-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates git && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/src/repomd/target/release/repomd-api /usr/local/bin/
CMD ["repomd-api"]
EXPOSE 8080
