FROM --platform=$BUILDPLATFORM rust:1.85-slim AS builder
ARG TARGETPLATFORM

RUN apt-get update && apt-get install -y musl-tools
RUN case "$TARGETPLATFORM" in \
      "linux/amd64") echo "x86_64-unknown-linux-musl" > /target.txt ;; \
      "linux/arm64") echo "aarch64-unknown-linux-musl" > /target.txt ;; \
      *) echo "Unsupported platform: $TARGETPLATFORM" && exit 1 ;; \
    esac && \
    rustup target add $(cat /target.txt)

WORKDIR /app
COPY . .
RUN cargo build --release --bin mcp-shim --target $(cat /target.txt) && \
    cp target/$(cat /target.txt)/release/mcp-shim /mcp-shim

FROM scratch
COPY --from=builder /mcp-shim /mcp-shim
ENTRYPOINT ["/mcp-shim"]
