FROM rust:1.85-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked --bin greenharvest

FROM debian:bookworm-slim
RUN groupadd -g 65532 nonroot && useradd -u 65532 -g 65532 -m -s /usr/sbin/nologin nonroot
COPY --from=builder /src/target/release/greenharvest /usr/local/bin/greenharvest
USER 65532:65532
WORKDIR /work
ENTRYPOINT ["/usr/local/bin/greenharvest"]
