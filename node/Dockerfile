FROM rust:bullseye AS builder

WORKDIR /usr/src/app

COPY Cargo.docker.toml ./Cargo.toml
COPY Cargo.lock ./
COPY node/ ./node/
COPY native-protocol/ ./native-protocol/

RUN cargo build --release --package node

FROM debian:bullseye-slim

WORKDIR /node

COPY --from=builder /usr/src/app/target/release/node .

EXPOSE 8080

CMD ["echo", "Especifica el archivo de configuración"]