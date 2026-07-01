FROM rust:1.75-slim AS builder

WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/pangu-cli /usr/local/bin/pangu
COPY --from=builder /app/target/release/pangu-desktop /usr/local/bin/pangu-desktop
COPY --from=builder /app/config /etc/pangu

RUN useradd -m pangu
USER pangu

ENV PANGU_CONFIG=/etc/pangu/config.yaml
ENV PANGU_HOME=/home/pangu/.pangu

ENTRYPOINT ["pangu"]
CMD ["--help"]
