# Laravel Rust Playground

A Docker-isolated sandbox for learning **Rust** and **[Laravel Rust](https://laravel.com)**, modeled after the developer workflow and CI gates in [`marcth-labs/proving-ground`](https://github.com).

No Rust, Node.js, PostgreSQL, Redis, or Laravel CLI installation is required on your host machine—only Docker.

## Prerequisites

- **Docker Engine** & **Docker Compose** (`docker compose`)
- **GNU Make** (`make`)

## Platform Support

| Platform | Support | Notes |
| :--- | :--- | :--- |
| **Linux (Ubuntu / Debian)** | Native (Recommended) | Works out of the box with Docker Engine, Docker Compose, and GNU Make. Host UID/GID `1000` maps cleanly to the container `dev` user. |
| **macOS (Apple Silicon & Intel)** | Supported | Works via Docker Desktop (or OrbStack / Colima). `make` and `bash` are included out of the box. |
| **Windows (WSL2 + Docker Desktop)** | Supported | Run inside a **WSL2 Ubuntu** shell and clone the repo onto the Linux filesystem (`~/...`) rather than `/mnt/c/...` for fast `cargo` compile times. |
| **Native Windows (PowerShell / CMD)** | Limited | Docker Compose runs, but GNU `make` is not installed by default and bind-mounting `C:\...` significantly slows down Rust compilation. |

## Quick Start

```bash
git clone https://github.com
cd laravel-rust-playground
cp .env.example .env
make up
make shell
```

## Common Commands (`make help`)

Run `make help` on your host to see every available target:

```bash
make up        # Build and start playground, Postgres 17, and Redis 7
make down      # Stop and remove containers
make shell     # Open a bash shell inside the playground container
make logs      # Tail container logs
make fmt       # Check Rust formatting across all Cargo projects
make clippy    # Run Clippy static analysis with warnings denied
make test      # Run cargo test across all Cargo projects
make check     # Run full quality gate (fmt + clippy + test)
make ci        # Build and run the Docker CI target locally
```

## Stack

- **Rust**: `1.100-slim-bookworm` (`rustc`, `cargo`, `clippy`, `rustfmt`)
- **Frontend Tooling**: Node.js `22` LTS
- **Framework CLI**: Laravel CLI (`~/.laravel/bin/laravel`)
- **Database & Cache**: PostgreSQL `17-alpine` · Redis `7-alpine`

## Repository Layout

```text
.
├── .github/workflows/ci.yml   # Automated formatting, Clippy, and test gates
├── Dockerfile                 # Multi-stage build (base, ci, dev, builder, prod)
├── docker-compose.yml         # Playground, PostgreSQL 17, and Redis 7 stack
├── Makefile                   # Host task runner for Docker and Rust quality gates
├── .gitattributes             # Enforces LF line endings and language diff drivers
└── .env.example               # Environment variable template
```

## Licence

Licensed under the **GNU General Public License v3.0**. See [`LICENSE`](LICENSE) for details.
