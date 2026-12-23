# docker-rust

[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![GitHub last commit (branch)](https://img.shields.io/github/last-commit/wolffaxn/docker-rust/main.svg)](https://github.com/wolffaxn/docker-rust)
[![Docker Pulls](https://img.shields.io/docker/pulls/wolffaxn/rust.svg)](https://hub.docker.com/r/wolffaxn/rust)
[![Docker Stars](https://img.shields.io/docker/stars/wolffaxn/rust.svg)](https://hub.docker.com/r/wolffaxn/rust)

> Docker image with rust installed.

# Setup

You'll need `docker` on your machine, as well as the `git` command.

Start a shell and clone this repository.

```bash
git clone https://github.com/wolffaxn/docker-rust.git
cd docker-rust
```

# Build and run images

## Set environment variables

To enable BuildKit builds, set `DOCKER_BUILDKIT=1` when invoking `docker build`.

```bash
export DOCKER_BUILDKIT=1
```

## Build (using docker command)

To build the `trixie-slim` image, run the following command.

```bash
docker build -t wolffaxn/rust:1.100.1-trixie-slim 1.100/trixie-slim
```

## Build (using Makefile)

Run this command to build the active Docker image.

```bash
make
```

## Run (using docker command)

Run these commands to verify the installed `cargo`, `rustc`, and `rustup` versions.

```bash
docker run --rm wolffaxn/rust:1.100.1-trixie-slim cargo --version
docker run --rm wolffaxn/rust:1.100.1-trixie-slim rustc --version
docker run --rm wolffaxn/rust:1.100.1-trixie-slim rustup --version
```

## License

Released under the MIT License. See [license](LICENSE.md) for details.
