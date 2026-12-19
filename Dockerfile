FROM rust:1.100.1-trixie AS builder

WORKDIR /prod

COPY . .
RUN cargo build --release

FROM debian:trixie-slim AS runner
# opentelemetry-otlp's reqwest verifies TLS against the OS trust store (no bundled roots)
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /prod/target/release/fly /bin
COPY --from=builder /prod/assets/ /assets/
COPY --from=builder /prod/shared/data/model/ /model/
COPY --from=builder /prod/blog/content/posts/ /blog/posts/
RUN ls -R .

CMD ./bin/fly --model-dir ./model --blog-content-dir ./blog/posts --opentelemetry --current-year 2027 --selectable-years "2024 2025 2026 2027"
