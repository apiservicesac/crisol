# Every Rust command runs inside Docker; nothing is installed on the host.
# The toolchain image is the Rust image with Paper Muncher (docker/toolchain).
RUST_BASE_IMAGE ?= rust:1-slim-bookworm
RUST_IMAGE ?= crisol-toolchain
HOST_UID ?= $(shell id -u)
HOST_GID ?= $(shell id -g)
# The database `make crisol` and `make serve` work on (make db-create creates it).
DATABASE ?= crisol
DATABASE_URL ?= postgres://crisol:crisol@127.0.0.1:55432/$(DATABASE)
DEV_DATABASE_CONTAINER ?= crisol-dev-postgres
# Each checkout (main, worktrees) gets its own test databases, so parallel runs never drop each other's.
# Tests run in parallel: each one clones its own database (see crates/crisol-testkit).
TEST_DATABASE_PREFIX ?= $(subst -,_,$(notdir $(CURDIR)))_test
NODE_IMAGE ?= node:24
# make serve listens on SERVER_HOST:SERVER_PORT (loopback: the dev server's cookies are not Secure).
SERVER_HOST ?= 127.0.0.1
SERVER_PORT ?= 8090
CARGO_DENY_VERSION ?= 0.22.3
# cargo-deny fetches the RustSec database with git, which the slim image lacks.
DENY_IMAGE ?= rust:1-bookworm
WEB_DEV_PORT ?= 5190
# The e2e smoke suite: a throwaway database per checkout, served on E2E_PORT, driven by Playwright's image.
E2E_PORT ?= 8091
E2E_DATABASE ?= $(subst -,_,$(notdir $(CURDIR)))_e2e
E2E_MODULES ?= base,mail,analytic,portal
E2E_PASSWORD ?= crisol-e2e
PLAYWRIGHT_IMAGE ?= mcr.microsoft.com/playwright:v1.65.2-noble

DOCKER_RUN = docker run --rm --network host \
	-u $(HOST_UID):$(HOST_GID) \
	-e CARGO_HOME=/workspace/.cargo-home \
	-e DATABASE_URL=$(DATABASE_URL) \
	-e CRISOL_TEST_DATABASE_PREFIX=$(TEST_DATABASE_PREFIX) \
	-e CI \
	-e CRISOL_PASSWORD \
	-v $(CURDIR):/workspace -w /workspace \
	$(RUST_IMAGE)

.PHONY: toolchain build release test snapshots lint fmt deny bench cargo crisol db-up db-create db-down serve web-install web-dev web-build web-test web-format web-check web-audit e2e-server web-e2e

# Builds the toolchain image; Docker's cache makes it instant once built.
toolchain:
	docker build -q --build-arg RUST_BASE_IMAGE=$(RUST_BASE_IMAGE) -t $(RUST_IMAGE) docker/toolchain >/dev/null

build: toolchain
	$(DOCKER_RUN) cargo build --workspace

test: toolchain
	$(DOCKER_RUN) cargo test --workspace --all-features

# Rewrites the API snapshots of crisol-server (tests/integration/snapshots)
# and shrinks the kernel's module-literal allowlist to what the code still
# needs; review the diff and say why in the commit.
snapshots: toolchain
	$(DOCKER_RUN) sh -c "CRISOL_UPDATE_SNAPSHOTS=1 cargo test -p crisol-server -p crisol-cli --all-features --test integration -- snapshot module_literal"

lint: toolchain
	$(DOCKER_RUN) sh -c "rustup component add clippy rustfmt >/dev/null 2>&1; cargo fmt --all -- --check && cargo clippy --workspace --all-targets --all-features -- -D warnings"

fmt: toolchain
	$(DOCKER_RUN) sh -c "rustup component add rustfmt >/dev/null 2>&1; cargo fmt --all"

# Advisories (RustSec), licenses, sources and duplicates of the dependency
# tree with cargo-deny (deny.toml), built into .cargo-home only when that
# version is missing (a restored cache may already hold it).
deny:
	$(DOCKER_RUN:$(RUST_IMAGE)=$(DENY_IMAGE)) sh -c "cargo deny --version 2>/dev/null | grep -q ' $(CARGO_DENY_VERSION)$$' || cargo install --locked --quiet --force cargo-deny --version $(CARGO_DENY_VERSION); cargo deny --locked check"

# The release binary a deployment runs (target/release/crisol).
release: toolchain
	$(DOCKER_RUN) cargo build --release -p crisol-cli

# make bench RECORDS=10000 ARGS="--modules mail --user admin --check bench/reference.json"
bench: toolchain
	$(DOCKER_RUN) cargo run --release -p crisol-cli --features bench -- bench --records $(or $(RECORDS),1000000) $(ARGS)

# Pass any cargo command: make cargo ARGS="add -p crisol-core serde"
cargo: toolchain
	$(DOCKER_RUN) cargo $(ARGS)

# Any command of the crisol binary on DATABASE: make crisol ARGS="module-install base,mail"
crisol: toolchain
	$(DOCKER_RUN) cargo run -q -p crisol-cli -- $(ARGS)

db-up:
	docker start $(DEV_DATABASE_CONTAINER) >/dev/null 2>&1 || docker run -d --name $(DEV_DATABASE_CONTAINER) \
		-e POSTGRES_USER=crisol -e POSTGRES_PASSWORD=crisol -e POSTGRES_DB=crisol \
		-p 127.0.0.1:55432:5432 postgres:17 -c shared_buffers=1GB -c max_wal_size=4GB

# Creates DATABASE on the development PostgreSQL unless it exists.
db-create:
	docker exec $(DEV_DATABASE_CONTAINER) sh -c "until pg_isready -q -U crisol; do sleep 1; done; psql -U crisol -d postgres -tAc \"SELECT 1 FROM pg_database WHERE datname = '$(DATABASE)'\" | grep -q 1 || createdb -U crisol '$(DATABASE)'"

db-down:
	docker stop $(DEV_DATABASE_CONTAINER)

# Runs the server on SERVER_PORT for DATABASE with the built web client (make web-build first);
# reports print as PDF with the toolchain's Paper Muncher.
serve: toolchain
	$(DOCKER_RUN) cargo run -p crisol-cli -- serve --listen $(SERVER_HOST):$(SERVER_PORT) --web-dir web/dist --insecure-cookie $(ARGS)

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

# A throwaway database (E2E_DATABASE, dropped first) with E2E_MODULES and the admin user's password E2E_PASSWORD,
# served on E2E_PORT with the built client (make web-build first). Runs in the foreground until stopped.
e2e-server: DATABASE_URL = postgres://crisol:crisol@127.0.0.1:55432/$(E2E_DATABASE)
e2e-server: toolchain
	docker run --rm --network host -e PGPASSWORD=crisol postgres:17 sh -c "dropdb -h 127.0.0.1 -p 55432 -U crisol --if-exists --force $(E2E_DATABASE) && createdb -h 127.0.0.1 -p 55432 -U crisol $(E2E_DATABASE)"
	$(DOCKER_RUN) cargo run -q -p crisol-cli -- module-install $(E2E_MODULES)
	CRISOL_PASSWORD=$(E2E_PASSWORD) $(DOCKER_RUN) cargo run -q -p crisol-cli -- user-password admin
	$(DOCKER_RUN) cargo run -q -p crisol-cli -- serve --listen 127.0.0.1:$(E2E_PORT) --web-dir web/dist --insecure-cookie

# The Playwright smoke suite (web/e2e) against the server of make e2e-server.
web-e2e:
	docker run --rm --network host --ipc host \
		-u $(HOST_UID):$(HOST_GID) \
		-e HOME=/workspace/web/.home -e CI \
		-e E2E_BASE_URL=http://127.0.0.1:$(E2E_PORT) -e E2E_PASSWORD=$(E2E_PASSWORD) \
		-v $(CURDIR):/workspace -w /workspace/web \
		$(PLAYWRIGHT_IMAGE) node_modules/.bin/playwright test $(ARGS)
