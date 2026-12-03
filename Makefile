.PHONY: help up down restart shell logs fmt clippy test check ci

SHELL := /bin/bash

help: ## Show available targets
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-12s\033[0m %s\n", $$1, $$2}'

up: ## Build and start the Docker Compose stack
	@if [ ! -f .env ]; then cp .env.example .env && echo "Created .env from .env.example"; fi
	docker compose up -d --build
	docker compose exec playground bash -c 'sudo chown -R "$$(id -u):$$(id -g)" /usr/local/cargo'

down: ## Stop and remove containers
	docker compose down

restart: ## Restart the Docker Compose stack
	docker compose restart

shell: ## Open an interactive bash shell in the playground container
	docker compose exec playground bash

logs: ## Follow Docker Compose logs
	docker compose logs -f

fmt: ## Check Rust formatting across all Cargo.toml projects
	docker compose exec playground bash -c '\
		manifests=$$(find /workspace -maxdepth 3 -name Cargo.toml); \
		if [ -z "$$manifests" ]; then echo "No Cargo.toml found yet — skipping fmt."; exit 0; fi; \
		for m in $$manifests; do echo "==> cargo fmt --check ($$m)"; cargo fmt --manifest-path "$$m" --check || exit 1; done'

clippy: ## Run Clippy static analysis across all Cargo.toml projects
	docker compose exec playground bash -c '\
		manifests=$$(find /workspace -maxdepth 3 -name Cargo.toml); \
		if [ -z "$$manifests" ]; then echo "No Cargo.toml found yet — skipping clippy."; exit 0; fi; \
		for m in $$manifests; do echo "==> cargo clippy ($$m)"; cargo clippy --manifest-path "$$m" --all-targets -- -D warnings || exit 1; done'

test: ## Run cargo test across all Cargo.toml projects
	docker compose exec playground bash -c '\
		manifests=$$(find /workspace -maxdepth 3 -name Cargo.toml); \
		if [ -z "$$manifests" ]; then echo "No Cargo.toml found yet — skipping tests."; exit 0; fi; \
		for m in $$manifests; do echo "==> cargo test ($$m)"; cargo test --manifest-path "$$m" || exit 1; done'

check: fmt clippy test ## Run all quality gates (fmt, clippy, test)

ci: ## Build and execute the Dockerfile CI target locally
	docker build --target ci -t laravel-rust-playground-ci .
	docker run --rm laravel-rust-playground-ci
