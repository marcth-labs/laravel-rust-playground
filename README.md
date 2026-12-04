# Laravel Rust Playground

A Docker-isolated sandbox for learning **Rust** and **[Laravel Rust](https://laravel.com)**, modeled after the developer workflow and CI gates in [`marcth-labs/proving-ground`](https://github.com/marcth-labs/proving-ground).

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
git clone https://github.com/marcth-labs/laravel-rust-playground.git
cd laravel-rust-playground
make up
make shell
```

## Projects

### [`apps/hello-laravel-rust`](apps/hello-laravel-rust/README.md)
A full-stack Laravel Rust web application (see the [app README](apps/hello-laravel-rust/README.md) for project-specific details). Ports `8000` (app) and `5173` (Vite) are forwarded to your host by `docker-compose.yml`.

Inside `make shell`:

```bash
cd apps/hello-laravel-rust
cp .env.example .env
rm -rf public/hot public/build   # Clear any stale Vite HMR or static build artifacts
npm install
npm run dev -- --host 0.0.0.0   # Starts server (0.0.0.0:8000), queue worker, and Vite (0.0.0.0:5173)
```

Once the server is running, open **[http://localhost:8000](http://localhost:8000)** in your browser.

> **Browser Setup (WebGPU Canvas on Linux):** The welcome screen renders an interactive WebGPU particle terrain (`resources/js/welcome/terrain.ts`). If it falls back to a static sky image on Linux (Ubuntu/Debian):
> * **Chrome / Chromium:** Open `chrome://flags` and enable **Override software rendering list** (`#ignore-gpu-blocklist`), **Vulkan** (`#enable-vulkan`), and **Unsafe WebGPU Support** (`#enable-unsafe-webgpu`), then relaunch.
> * **Firefox:** Open `about:config` and set `dom.webgpu.enabled` to `true`.

### Learning Progress (*The Rust Programming Language*)

Following the [Brown University interactive edition](https://rust-book.cs.brown.edu/) of *The Rust Programming Language* (an experimental fork with interactive quizzes and Aquascope ownership visualizations). Each chapter is implemented as a standalone crate under `crates/` and tracked via a GitHub issue:

| Chapter | Crate | Issue | Status |
| :--- | :--- | :--- | :--- |
| **1. Getting Started** | [`crates/ch01_hello_cargo`](crates/ch01_hello_cargo) | [#9](https://github.com/marcth-labs/laravel-rust-playground/issues/9) | Completed |
| **2. Programming a Guessing Game** | [`crates/ch02_guessing_game`](crates/ch02_guessing_game) | [#11](https://github.com/marcth-labs/laravel-rust-playground/issues/11) | Completed |
| **3. Common Programming Concepts** | `crates/ch03_common_programming_concepts` | [#13](https://github.com/marcth-labs/laravel-rust-playground/issues/13) | In Progress |
| **4. Understanding Ownership** | `crates/ch04_understanding_ownership` | N/A | Todo |
| **5. Using Structs to Structure Related Data** | `crates/ch05_structs` | N/A | Todo |
| **6. Enums and Pattern Matching** | `crates/ch06_enums_pattern_matching` | N/A | Todo |
| **7. Managing Growing Projects with Packages, Crates, and Modules** | `crates/ch07_packages_crates_modules` | N/A | Todo |
| **8. Common Collections** | `crates/ch08_common_collections` | N/A | Todo |
| **9. Error Handling** | `crates/ch09_error_handling` | N/A | Todo |
| **10. Generic Types, Traits, and Lifetimes** | `crates/ch10_generics_traits_lifetimes` | N/A | Todo |
| **11. Writing Automated Tests** | `crates/ch11_automated_tests` | N/A | Todo |
| **12. An I/O Project: Building a Command Line Program** | `crates/ch12_minigrep` | N/A | Todo |
| **13. Functional Language Features: Iterators and Closures** | `crates/ch13_iterators_closures` | N/A | Todo |
| **14. More About Cargo and Crates.io** | `crates/ch14_cargo_crates_io` | N/A | Todo |

> **Planned Refactor (Chapter 14):** Upon completing Chapter 14 (*Cargo Workspaces*), the standalone chapter crates under `crates/` will be refactored into a unified **Cargo Workspace** so they share a single `Cargo.lock` and `target/` build cache.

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
├── apps/
│   └── hello-laravel-rust/    # Full-stack Laravel Rust web application
├── crates/
│   ├── ch01_hello_cargo/      # Chapter 1: Getting Started
│   └── ch02_guessing_game/    # Chapter 2: Programming a Guessing Game
├── Dockerfile                 # Multi-stage build (base, ci, dev, builder, prod)
├── docker-compose.yml         # Playground, PostgreSQL 17, and Redis 7 stack
├── Makefile                   # Host task runner for Docker and Rust quality gates
├── .gitattributes             # Enforces LF line endings and language diff drivers
└── .env.example               # Environment variable template
```

## Licence

Licensed under the **GNU General Public License v3.0**. See [`LICENSE`](LICENSE) for details.
