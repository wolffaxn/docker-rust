# AGENTS.md

## Project Overview

`docker-rust` builds Debian-based Docker images with the Rust toolchain (`rustc`, `cargo`, `rustup`) installed,
published on Docker Hub as `wolffaxn/rust`.

- **Primary tooling:** Docker (with optional BuildKit via `DOCKER_BUILDKIT=1`) and GNU Make (`Makefile`)
- **Active base image & toolchain:** `debian:trixie-slim` with `rustup-init` (`--profile minimal`), multi-arch
  (`amd64`/`arm64`), and OCI standard labels (`org.opencontainers.image.*`)
- **Versioned variants:** `<major>.<minor>/<variant>/Dockerfile` (active: `1.100/trixie-slim/`; historical:
  `1.47/buster-slim/`, `1.48/buster-slim/`)
- **CI/CD & automation:** `.github/workflows/ci.yml` (Hadolint + Docker Buildx build + smoke tests); GitHub maintenance
  uses `.github/dependabot.yml` (`docker` and `github-actions` with 7-day cooldown), `.github/stale.yml`,
  `.github/CODEOWNERS`, and issue/PR templates

## Repository Structure

- `VERSION` — Active Rust version (`major.minor.patch`, currently `1.100.1`) read by `Makefile` and CI
- `Makefile` — Builds `wolffaxn/rust:<VERSION>-<OS>` and passes Git/build metadata args (`all` -> `build-trixie-slim`)
- `1.100/trixie-slim/Dockerfile` — Active multi-stage Dockerfile (`base`, `builder`, OCI metadata) for `amd64`/`arm64`
- `1.47/buster-slim/Dockerfile`, `1.48/buster-slim/Dockerfile` — Historical Debian Buster Dockerfiles (frozen)
- `example/main.rs` — Minimal standalone Rust smoke-test source (compiled binary `example/helloworld` is gitignored)
- `.editorconfig` — Repository formatting rules
- `.github/workflows/ci.yml` — Lint, build, and smoke-test pipeline (actions pinned to 40-char commit SHAs)
- `.github/` — `CODEOWNERS`, `dependabot.yml`, `stale.yml`, PR template, and issue templates
- `README.md`, `LICENSE.md`, `.gitignore` — Documentation, MIT license, and ignore rules

## Build, Run & Verification Commands

### Build with Make

```bash
export DOCKER_BUILDKIT=1
make
# Equivalent explicit target:
make build-trixie-slim
```

### Build directly with Docker

```bash
docker build -t wolffaxn/rust:1.100.1-trixie-slim 1.100/trixie-slim
```

To populate OCI image metadata labels (as `Makefile` and CI do), pass `--build-arg BUILD_DATE=...`,
`--build-arg VCS_REF=...`, and `--build-arg VCS_URL=...`.

### Verify a built image

```bash
docker run --rm wolffaxn/rust:1.100.1-trixie-slim cargo --version
docker run --rm wolffaxn/rust:1.100.1-trixie-slim rustc --version
docker run --rm wolffaxn/rust:1.100.1-trixie-slim rustup --version
docker run --rm -v "${PWD}/example:/work:ro" wolffaxn/rust:1.100.1-trixie-slim \
  sh -c 'rustc /work/main.rs -o /tmp/helloworld && /tmp/helloworld'
```

## Conventions & Important Details

- **Coupled version updates:** Changing the active Rust version requires updating:
  1. `VERSION` (full `major.minor.patch`), which `Makefile` and `.github/workflows/ci.yml` split to locate
     `<major>.<minor>/<variant>/Dockerfile` and tag `wolffaxn/rust:<VERSION>-<OS>`.
  2. `<major>.<minor>/<variant>/Dockerfile` (`ENV RUST_VERSION=...`).
  3. `.github/dependabot.yml` (`directory` for the `docker` ecosystem when `<major>.<minor>/<variant>` changes).
  4. `README.md` and `AGENTS.md` version references.
- **Rustup SHA-256 verification:** The active Dockerfile downloads `rustup-init` for `amd64`
  (`x86_64-unknown-linux-gnu`) or `arm64` (`aarch64-unknown-linux-gnu`) and verifies it with `sha256sum -c`. Whenever
  `RUSTUP_VERSION` changes, update both SHA-256 checksums from
  `https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/<target>/rustup-init.sha256`.
- **Network constraints:** `docker build` requires network access to fetch Debian packages and `rustup-init`.
- **Make metadata dependencies:** `Makefile` runs `git rev-parse --short HEAD` and `git config --get remote.origin.url`
  at evaluation time to set `VCS_REF` and `VCS_URL`.
- **Formatting (`.editorconfig`):** UTF-8, LF line endings, trailing newline, max 120 chars; 2-space indent for
  `Dockerfile`, `*.md`, and `*.yml`/`*.yaml`; tab indent (size 4) for `Makefile`; trim trailing whitespace except in
  `*.md`.
- **CI security:** Keep third-party GitHub Actions pinned to 40-character commit SHAs with version comments and minimal
  `permissions:`.
- **Commit messages:** Prefer concise lowercase Conventional Commits (e.g., `chore(docker): bump rust to 1.100.1`).

## Agent Guidelines

- Keep changes minimal, focused, and aligned with `.editorconfig` and the `<major>.<minor>/<variant>/Dockerfile` layout.
- Do not modify historical version directories (`1.47/`, `1.48/`) unless explicitly asked.
- After Dockerfile or `Makefile` changes, verify with `make` (or `docker build`) and run the `cargo`, `rustc`, `rustup`,
  and `example/main.rs` smoke checks against the built image when Docker and network access are available.
- Update this `AGENTS.md` whenever repository structure, image variants, build targets, or CI workflows change.
