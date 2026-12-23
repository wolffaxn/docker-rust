FROM debian:trixie-slim AS base

ENV DEBIAN_FRONTEND=noninteractive
# hadolint ignore=DL3008
RUN set -eux; \
  apt-get update -qq; \
  apt-get install -qq --no-install-recommends \
    # build-essential without dpkg-dev (see https://packages.debian.org/stable/devel/build-essential)
    g++ \
    gcc \
    libc6-dev \
    make \
    ca-certificates \
  ; \
  rm -rf /var/lib/apt/lists/*

FROM base AS builder

ENV RUST_VERSION=1.100.1
ENV RUSTUP_VERSION=1.29.4
ENV CARGO_HOME=/usr/local/cargo
ENV RUSTUP_HOME=/usr/local/rustup
ENV PATH="${CARGO_HOME}/bin:${PATH}"

ENV DEBIAN_FRONTEND=noninteractive
# hadolint ignore=DL3008
RUN set -eux; \
  dpkgArch="$(dpkg --print-architecture)"; \
  case "${dpkgArch##*-}" in \
    amd64) \
      rustArch='x86_64-unknown-linux-gnu'; \
      # https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init.sha256
      rustupSha256='dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13'; \
      ;; \
    arm64) \
      rustArch='aarch64-unknown-linux-gnu'; \
      # https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/aarch64-unknown-linux-gnu/rustup-init.sha256
      rustupSha256='62688ed6e38d7331725d3d7d6029811188350be85d74f07f6edf22929a8a9125'; \
      ;; \
    *) \
      echo >&2 "unsupported architecture: ${dpkgArch}"; \
      exit 1; \
      ;; \
  esac; \
  apt-get update -qq; \
  apt-get install -qq --no-install-recommends curl; \
  url="https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/${rustArch}/rustup-init"; \
  curl -fsSLo /tmp/rustup-init "${url}"; \
  printf '%s  /tmp/rustup-init\n' "${rustupSha256}" > /tmp/rustup-init.sha256; \
  sha256sum -c /tmp/rustup-init.sha256; \
  chmod +x /tmp/rustup-init; \
  /tmp/rustup-init -y \
    --default-toolchain "${RUST_VERSION}" \
    --default-host "${rustArch}" \
    --no-modify-path \
    --profile minimal; \
  rm -rf /tmp/rustup-init /tmp/rustup-init.sha256; \
  chmod -R a+w "${CARGO_HOME}" "${RUSTUP_HOME}"; \
  apt-get purge --auto-remove -y curl; \
  apt-get clean; \
  rm -rf /var/lib/apt/lists/*

FROM builder

ARG BUILD_DATE
ARG VCS_REF
ARG VCS_URL

LABEL org.opencontainers.image.authors="Alexander Wolff <wolffaxn@gmail.com>" \
  org.opencontainers.image.created="${BUILD_DATE}" \
  org.opencontainers.image.description="Debian-based Docker image with the Rust toolchain installed." \
  org.opencontainers.image.licenses="MIT" \
  org.opencontainers.image.revision="${VCS_REF}" \
  org.opencontainers.image.source="${VCS_URL}" \
  org.opencontainers.image.title="docker-rust" \
  org.opencontainers.image.version="${RUST_VERSION}"
