# Crisol ERP — working rules

Crisol ERP is an open source ERP in Rust: modular and inheritable, with predictable SQL. The design lives in `docs/` (start with `docs/01-architecture.md`, then `docs/15-writing-a-module.md`).

## Toolchain

- Everything runs in Docker through the Makefile; nothing is installed on the host.
  - `make build`, `make test`, `make lint`, `make fmt`, `make bench RECORDS=1000000`
  - `make cargo ARGS="..."` for any other cargo command.
  - `make db-up` starts the dev PostgreSQL (`crisol-dev-postgres`, 127.0.0.1:55432). Never point tests at another database.
  - Tests run in parallel, one integration test binary per crate (`tests/integration/`). Each test takes its own database from `crisol-testkit` (`TestDatabase`, `DatabaseTemplate`): never a fixed database name, and starting states with modules installed come from templates. Templates are named after a content hash (`SourceFingerprint`): templates of workspace modules follow `Cargo.toml`, `Cargo.lock` and every crate under `crates/` and `modules/` except their `tests/` and the crates nothing installs through (`crisol-server`, `crisol-cli`, `crisol-pdf`); a template built by test code (`DatabaseTemplate::prepare`, a module a test defines) also follows the whole crate of that code. A crate a module or the testkit comes to depend on must leave `SourceFingerprint::UNBUILT_CRATES`.
- Rust edition 2024, latest stable toolchain from the `rust:1-slim-bookworm` image.

## Code style

- Everything in English: code, comments, messages, docs inside crates. Spanish goes to `.po` files.
- Object oriented: one type (struct, enum or trait) per file, file named after the type in snake_case. `mod.rs`/`lib.rs` only declare and re-export.
- Folders group the files of one concern (`crates/crisol-loader/src/translations/`, `modules/base/src/models/partners/`); a crate's API is re-exported from its root and items it keeps to itself are `pub(crate)`. The crate map and the dependency rules are in `docs/01-architecture.md`: the kernel never depends on a module, `base` holds no infrastructure (`crisol-transport`), the server only transports.
- A module is declared in its `manifest.toml` (`#[module(manifest = "manifest.toml")]`): data files, dependencies and texts are never repeated in Rust. Models are named through their type (`User::NAME`, `Job::TABLE`), never spelled.
- Superuser code goes through `environment.as_superuser(async |environment| ..)`; external identifiers through `environment.reference(..)`; fixed domains through the typed `Domain` constructors.
- Behaviour lives in `impl` blocks; no free functions outside `main.rs` and tests.
- Descriptive names: `context`, `record`, `field_name`, never `ctx`, `r`, `k`, `v`, `fn`.
- Constants are associated constants of the type that owns them, never loose module constants.
- One responsibility per file, type and method. No over-engineering, no dead code.
- Errors: one error enum per crate (`thiserror`), no `unwrap()` outside tests. A message for the user is a `CodeTerm` raised through `environment.user_error(..)` (constraints answer a `UserMessage`); missing records are `CrisolError::Missing` (`OrmError::missing(..)`), failures of the server itself `CrisolError::Internal`; never a translation looked up by its English text.
- SQL: identifiers always go through the quoting helper; values are always bound parameters, never formatted into SQL.

## Dependencies

No new dependency without the lead's approval. Before proposing one, vet it: years in use, downloads, maintainers or organization, recent release, security advisories. Use the latest maintained version.

## Commits

Granular commits, authored by the user only. Never add Co-Authored-By or AI attribution.
