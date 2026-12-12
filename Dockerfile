FROM rust:1-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim
COPY --from=build /app/target/release/ttsbot /usr/local/bin/ttsbot
RUN install -d -o nobody /data
ENV DATA_DIR=/data
USER nobody
CMD ["ttsbot"]
