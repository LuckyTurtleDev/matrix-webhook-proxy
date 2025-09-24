FROM rust AS builder

RUN rustup target add x86_64-unknown-linux-musl
RUN apt-get update
RUN apt-get install -y musl-dev musl-tools
COPY . /build
WORKDIR /build
RUN cargo install --locked --target x86_64-unknown-linux-musl --path .



FROM scratch

COPY --from=builder /usr/local/cargo/bin/matrix-webhook-proxy /matrix-webhook-proxy
CMD ["/matrix-webhook-proxy"]