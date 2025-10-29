# 코드 10-16 가장 단순한 Dockerfile

FROM rust:latest AS builder

COPY ./ ./

RUN cargo build --release

CMD ["./target/release/rust-web-dev"]