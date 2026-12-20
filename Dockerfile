FROM rust:1.100.1-alpine AS builder
WORKDIR /app
RUN apk add --no-cache musl-dev openssl-dev pkgconfig
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY migrations ./migrations
COPY src ./src
RUN cargo build --release

FROM alpine:3.20
RUN apk add --no-cache ca-certificates libssl3
WORKDIR /app
COPY --from=builder /app/target/release/pocket_money_server /usr/local/bin/server
EXPOSE 3000
USER nobody
ENTRYPOINT ["/usr/local/bin/server"]
