# Stage 1: Build frontend assets (React + Inertia + Tailwind)
FROM node:24-alpine AS frontend
WORKDIR /app

COPY package*.json tsconfig.json vite.config.ts ./
RUN npm ci || npm install

COPY resources ./resources
COPY public ./public
RUN npm run build

# Stage 2: Build Rust release binary
FROM rust:1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY src ./src
COPY database ./database

RUN cargo build --release

# Stage 3: Minimal runtime image
FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/laravel-rust-demo ./laravel-rust-demo
COPY --from=frontend /app/public ./public
COPY --from=frontend /app/resources/views ./resources/views
COPY .env.example ./.env.example

RUN mkdir -p storage/app storage/logs

EXPOSE 8000

CMD ["sh", "-c", "./laravel-rust-demo migrate --force && ./laravel-rust-demo serve --host 0.0.0.0 --port 8000"]
