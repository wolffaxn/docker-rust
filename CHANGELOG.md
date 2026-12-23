# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-23

### Added

- Multi-stage, multi-architecture (`amd64`/`arm64`) `debian:trixie-slim` Dockerfile (`1.100/trixie-slim/Dockerfile`)
  installing Rust `1.100.1` via `rustup-init` `1.29.4` (`--profile minimal`) with OCI standard labels
  (`org.opencontainers.image.*`).
- `VERSION` file (`1.100.1`) and `Makefile` (`all` -> `build-trixie-slim`) injecting `BUILD_DATE`, `VCS_REF`, and
  `VCS_URL` build arguments into `wolffaxn/rust:<VERSION>-<OS>` images.
- GitHub Actions CI workflow (`.github/workflows/ci.yml`) running Hadolint, Docker Buildx builds, and `cargo`,
  `rustc`, `rustup`, and `example/main.rs` smoke tests.
- Standalone Rust smoke-test example (`example/main.rs`) with proper `Result<(), Error>` error handling.
- Repository documentation and GitHub automation: `README.md`, `AGENTS.md`, `LICENSE.md` (MIT), `.editorconfig`,
  `.github/CODEOWNERS`, `.github/dependabot.yml` (weekly updates with 7-day cooldown for `docker` and
  `github-actions`), `.github/stale.yml`, and issue/PR templates.

### Security

- SHA-256 checksum verification of `rustup-init` downloads for both `x86_64-unknown-linux-gnu` and
  `aarch64-unknown-linux-gnu` targets.
- Hardened CI workflow with third-party GitHub Actions pinned to 40-character commit SHAs, least-privilege
  `permissions:`, and `persist-credentials: false` on read-only checkouts.

[Unreleased]: https://github.com/wolffaxn/docker-rust/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/wolffaxn/docker-rust/releases/tag/v0.1.0
