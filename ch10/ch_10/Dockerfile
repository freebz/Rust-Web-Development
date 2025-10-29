# 코드 10-16 가장 단순한 Dockerfile

FROM rust:latest AS builder

COPY ./ ./

RUN export RUST_WEB_DEV_VERSION=1.0.0     
RUN cargo build --release

CMD ["./target/release/rust-web-dev"]