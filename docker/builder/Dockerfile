FROM rust:1.90.0

RUN apt-get update \
  && apt-get install -y --no-install-recommends default-libmysqlclient-dev libclang-dev pkg-config \
  && rm -rf /var/lib/apt/lists/*

RUN cargo install diesel_cli --no-default-features --features mysql

RUN rustup component add clippy

ENV CARGO_BUILD_TARGET_DIR=/tmp/target

COPY entrypoint.sh /
RUN chmod +x /entrypoint.sh

WORKDIR /app

CMD ["/bin/sh", "-c", "/docker-entrypoint.sh"].