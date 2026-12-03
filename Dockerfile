# ==========================================
# Stage 1: Base (Rust 1.100 + Node.js 22 + C headers)
# ==========================================
FROM node:22-bookworm-slim AS node-base
FROM rust:1.100-slim-bookworm AS base

ENV DEBIAN_FRONTEND=noninteractive

# Copy Node.js 22 LTS & npm directly from official Node image
COPY --from=node-base /usr/local/bin/node /usr/local/bin/
COPY --from=node-base /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
    && ln -s /usr/local/lib/node_modules/corepack/dist/corepack.js /usr/local/bin/corepack

# Install system dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    git \
    libpq-dev \
    libssl-dev \
    pkg-config \
    sudo \
    xz-utils \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user matching host Linux UID/GID (default 1000)
ARG USERNAME=marc
ARG USER_UID=1000
ARG USER_GID=$USER_UID

RUN groupadd --gid $USER_GID $USERNAME \
    && useradd --uid $USER_UID --gid $USER_GID -m -s /bin/bash $USERNAME \
    && echo "$USERNAME ALL=(ALL) NOPASSWD:ALL" >> /etc/sudoers.d/$USERNAME \
    && chmod 0440 /etc/sudoers.d/$USERNAME \
    && mkdir -p /workspace /usr/local/cargo \
    && chown -R $USER_UID:$USER_GID /workspace /usr/local/cargo

# ==========================================
# Stage 2: CI (Linting, Formatting & Tests)
# ==========================================
FROM base AS ci

RUN rustup component add clippy rustfmt

WORKDIR /workspace
COPY --chown=$USER_UID:$USER_GID . .

USER $USERNAME

CMD ["bash", "-c", "cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test"]

# ==========================================
# Stage 3: Development (Non-root Playground)
# ==========================================
FROM base AS dev

RUN rustup component add clippy rustfmt

USER $USERNAME
ENV PATH="/home/${USERNAME}/.laravel/bin:${PATH}"

# Install the Laravel CLI (NOTE: must end with /install.sh)
RUN curl -fsSL https://laravel.com/install.sh | sh \
    && laravel --version \
    && node -v \
    && rustc --version

WORKDIR /workspace

CMD ["sleep", "infinity"]

# ==========================================
# Stage 4: Production Builder
# ==========================================
FROM base AS builder

WORKDIR /app
COPY --chown=$USER_UID:$USER_GID . .

USER $USERNAME

RUN if [ -f package.json ]; then npm ci && npm run build; fi \
    && cargo build --release

# ==========================================
# Stage 5: Production Runtime (~100MB slim image)
# ==========================================
FROM debian:bookworm-slim AS prod

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libpq5 \
    libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -m -u 1000 appuser

USER appuser
WORKDIR /app

# Replace 'app' with your Cargo.toml package name when deploying
COPY --from=builder /app/target/release/app /usr/local/bin/app
COPY --from=builder /app/public ./public

EXPOSE 8000
CMD ["app"]
