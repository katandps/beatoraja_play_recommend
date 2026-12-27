FROM rust:1.99.0 AS build
RUN apt-get update \
  && apt-get install -y --no-install-recommends default-libmysqlclient-dev libclang-dev pkg-config \
  && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates crates
RUN cargo build --release --locked

FROM debian:stable-slim AS deploy
RUN apt update -y \
  && apt upgrade -y \
  && apt install -y openssl sqlite3 default-libmysqlclient-dev ca-certificates

COPY --from=build /app/target/release/server /usr/local/bin/server
ENTRYPOINT ["/usr/local/bin/server"]