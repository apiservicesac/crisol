# Every Rust command runs inside Docker; nothing is installed on the host.
# The toolchain image is the Rust image with Paper Muncher (docker/toolchain).
RUST_BASE_IMAGE ?= rust:1-slim-bookworm
RUST_IMAGE ?= crisol-toolchain
HOST_UID ?= $(shell id -u)
HOST_GID ?= $(shell id -g)
DATABASE_URL ?= postgres://crisol:crisol@127.0.0.1:55432/crisol
DEV_DATABASE_CONTAINER ?= crisol-dev-postgres
# Each checkout (main, worktrees) gets its own test databases, so parallel runs never drop each other's.
# Tests run in parallel: each one clones its own database (see crates/crisol-testkit).
TEST_DATABASE_PREFIX ?= $(subst -,_,$(notdir $(CURDIR)))_test
NODE_IMAGE ?= node:24
SERVER_PORT ?= 8090
PDF_ENGINE_CONTAINER ?= crisol-pdf
CARGO_DENY_VERSION ?= 0.22.3
# cargo-deny fetches the RustSec database with git, which the slim image lacks.
DENY_IMAGE ?= rust:1-bookworm
PDF_ENGINE_PORT ?= 9222
WEB_DEV_PORT ?= 5190

DOCKER_RUN = docker run --rm --network host \
	-u $(HOST_UID):$(HOST_GID) \
	-e CARGO_HOME=/workspace/.cargo-home \
	-e DATABASE_URL=$(DATABASE_URL) \
	-e CRISOL_TEST_DATABASE_PREFIX=$(TEST_DATABASE_PREFIX) \
	-e CRISOL_TEST_PDF_ENGINE_URL -e CI \
	-v $(CURDIR):/workspace -w /workspace \
	$(RUST_IMAGE)

.PHONY: toolchain build test lint fmt deny bench cargo db-up db-down pdf-up pdf-down serve web-install web-dev web-build web-test web-format web-check web-audit

# Builds the toolchain image; Docker's cache makes it instant once built.
toolchain:
	docker build -q --build-arg RUST_BASE_IMAGE=$(RUST_BASE_IMAGE) -t $(RUST_IMAGE) docker/toolchain >/dev/null

build: toolchain
	$(DOCKER_RUN) cargo build --workspace

test: toolchain
	$(DOCKER_RUN) cargo test --workspace

lint: toolchain
	$(DOCKER_RUN) sh -c "rustup component add clippy rustfmt >/dev/null 2>&1; cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings"

fmt: toolchain
	$(DOCKER_RUN) sh -c "rustup component add rustfmt >/dev/null 2>&1; cargo fmt --all"

# Advisories (RustSec), licenses, sources and duplicates of the dependency
# tree with cargo-deny (deny.toml), built into .cargo-home only when that
# version is missing (a restored cache may already hold it).
deny:
	$(DOCKER_RUN:$(RUST_IMAGE)=$(DENY_IMAGE)) sh -c "cargo deny --version 2>/dev/null | grep -q ' $(CARGO_DENY_VERSION)$$' || cargo install --locked --quiet --force cargo-deny --version $(CARGO_DENY_VERSION); cargo deny --locked check"

# make bench RECORDS=10000 ARGS="--modules mail --user admin --check bench/reference.json"
bench: toolchain
	$(DOCKER_RUN) cargo run --release -p crisol-cli -- bench --records $(or $(RECORDS),1000000) $(ARGS)

# Pass any cargo command: make cargo ARGS="add -p crisol-core serde"
cargo: toolchain
	$(DOCKER_RUN) cargo $(ARGS)

db-up:
	docker start $(DEV_DATABASE_CONTAINER) >/dev/null 2>&1 || docker run -d --name $(DEV_DATABASE_CONTAINER) \
		-e POSTGRES_USER=crisol -e POSTGRES_PASSWORD=crisol -e POSTGRES_DB=crisol \
		-p 127.0.0.1:55432:5432 postgres:17 -c shared_buffers=1GB -c max_wal_size=4GB

db-down:
	docker stop $(DEV_DATABASE_CONTAINER)

# The PDF engine of reports (Chromium, docker/crisol-pdf) on 127.0.0.1:PDF_ENGINE_PORT;
# give it to the server with: make serve ARGS="--pdf-engine-url http://127.0.0.1:9222".
pdf-up:
	docker build -q -t $(PDF_ENGINE_CONTAINER) docker/crisol-pdf >/dev/null
	docker start $(PDF_ENGINE_CONTAINER) >/dev/null 2>&1 || docker run -d --name $(PDF_ENGINE_CONTAINER) \
		-p 127.0.0.1:$(PDF_ENGINE_PORT):9222 $(PDF_ENGINE_CONTAINER)

pdf-down:
	docker stop $(PDF_ENGINE_CONTAINER)

# Runs the server on SERVER_PORT with the built web client (make web-build first).
serve: toolchain
	$(DOCKER_RUN) cargo run -p crisol-cli -- serve --listen 0.0.0.0:$(SERVER_PORT) --web-dir web/dist --insecure-cookie $(ARGS)

NODE_RUN = docker run --rm --network host \
	-u $(HOST_UID):$(HOST_GID) \
	-e HOME=/workspace/web/.home -e COREPACK_HOME=/workspace/web/.home/corepack \
	-e COREPACK_ENABLE_DOWNLOAD_PROMPT=0 \
	-e CRISOL_SERVER=http://127.0.0.1:$(SERVER_PORT) -e WEB_DEV_PORT=$(WEB_DEV_PORT) \
	-v $(CURDIR):/workspace -w /workspace/web \
	$(NODE_IMAGE)

web-install:
	$(NODE_RUN) sh -c "corepack pnpm install"

# Angular dev server on WEB_DEV_PORT, proxying /api to CRISOL_SERVER (web/proxy.conf.mjs).
web-dev:
	$(NODE_RUN) sh -c "corepack pnpm dev --host 0.0.0.0 --port $(WEB_DEV_PORT)"

web-build:
	$(NODE_RUN) sh -c "corepack pnpm build"

web-test:
	$(NODE_RUN) sh -c "corepack pnpm test"

web-format:
	$(NODE_RUN) sh -c "corepack pnpm format"

# Formatting, lint, type check, unit tests and production build, with zero warnings.
web-check:
	$(NODE_RUN) sh -c "corepack pnpm check"

# Known vulnerabilities of the web client's packages (the npm advisory database).
web-audit:
	$(NODE_RUN) sh -c "corepack pnpm audit"
