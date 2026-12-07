# 01 · Architecture

## Stack

| Layer | Choice | Why |
|---|---|---|
| Server language | Rust (edition 2024) | Low memory use, single binary, strong types for the domain |
| Async runtime | `tokio` | De facto standard |
| HTTP | `axum` | On top of tokio/hyper, simple, maintained by the tokio team |
| PostgreSQL | `sqlx` (driver and pool) with its own SQL builder in `crisol-db` | `sqlx` provides pool, types and TLS; Crisol generates the ORM's dynamic SQL with parameters always bound |
| Database | PostgreSQL 16 or later | The only supported database; `jsonb`, `ON CONFLICT`, `SKIP LOCKED` and `LISTEN/NOTIFY` are used |
| Decimals | `rust_decimal` ↔ `numeric` | No `f64` for money or quantities |
| Serialization | `serde`, `serde_json`, `toml` | |
| Logs and traces | `tracing` + optional OpenTelemetry | Every SQL query is recorded in a span with its duration |
| Passwords | `argon2` | |
| Reports | QWeb templates (`crisol-qweb`), printed by headless Chromium over the DevTools protocol (`crisol-pdf`, an optional service behind `PdfEngine`) | Odoo's templates, inheritance and layouts; no wkhtmltopdf; the engine can be swapped (`docs/13-reports.md`) |
| Translations | `.po` files (gettext) in Odoo's format | Odoo translators and their files work unchanged (`docs/07-translations.md`) |
| Web client | React + Vite + TypeScript + TanStack Query + Tailwind + Radix | Stack proven in production; attracts more contributors than a Rust/WASM frontend |

Every dependency is reviewed before it is added (age, usage, maintainers, security advisories) and pinned in `Cargo.lock` and `pnpm-lock.yaml`.

## Processes

There is a single `crisol` binary with subcommands:

```
crisol serve                  # --role all: HTTP + job workers + cron in the same process
crisol serve --role web       # HTTP only (to scale horizontally)
crisol serve --role worker    # background jobs and cron only
crisol db create <name>       # creates the database and installs base
crisol module install sale    # installs modules (syncs schema, loads data)
crisol module upgrade --all   # applies module migrations
crisol shell                  # query REPL on the registry (diagnostics)
crisol attachment-gc          # deletes stored files no attachment references
```

A small installation runs a single process. To scale, start several stateless `--role web` processes behind a load balancer and one or more `--role worker` processes. There are no in-memory sessions: sessions live in PostgreSQL (`session` table) with a short-lived local cache.

## One database per customer

- One database = one customer (as in Odoo). Inside it, multi-company is handled with `company_id`.
- For a SaaS, a pooler (pgdog or PgBouncer) routes by database name. This way one `crisol` process serves many databases, with one pool per database that is created on first use and closed when idle.
- The model registry is built once per **set of installed modules**, not per database: databases with the same modules share the in-memory registry.

A shared schema with `tenant_id` is ruled out for version 1. It complicates every index and query, and a light Rust process with a pool per database scales well to hundreds of databases per server.

## Request flow

```
HTTP (axum)
  └─ authentication (session cookie or API token)
      └─ Ctx { db, tx, user, company, companies_allowed, lang, tz, cache }
          └─ generic API  /api/v1/{model}/{op}   or   typed route of a module
              └─ ORM: model permissions → domain + company rule → SQL
                  └─ method override chain (modules in dependency order)
                      └─ COMMIT (or ROLLBACK), then the post-commit events
```

- **One transaction per request, at `READ COMMITTED`.** Locks are explicit (`FOR UPDATE`) only in the operations that need them (numbering, stock reservations). The whole request is not retried, as Odoo does.
- **Nothing external inside the transaction:** emails, SUNAT, webhooks and heavy PDFs are queued as jobs and sent after the commit (outbox pattern: the job is inserted in the same transaction and runs only if the commit happened).

## Background jobs and cron

- `crisol.job` table in PostgreSQL. Workers take jobs with `SELECT … FOR UPDATE SKIP LOCKED`, with retries using increasing wait times and a maximum number of attempts; the jobs of dead workers are recovered after their lease.
- Scheduled actions are `ir.cron` rows (Odoo 19's) that generate jobs; the same locking mechanism prevents double runs with several workers.
- Each module registers its handlers by name (`stock.recompute_forecast`, `sale.send_quotation`). See `docs/10-jobs.md`.

## Real time

PostgreSQL `LISTEN/NOTIFY` → the HTTP process → Server-Sent Events to the browser. It is used for notifications and to refresh open views. Redis is not needed. Not built yet: until then the web client polls the chatter, the inbox and the activity menu (`docs/11-messaging.md`).

## Attachments

- Binaries are never stored in the database. `ir.attachment` stores the metadata (and, as in Odoo, links binary and image fields to their record through `res_field`), and the content goes to content-addressed storage (SHA-256 hash): local disk (`filestore/<database>`) or S3-compatible later, behind the `AttachmentStore` trait.
- Deduplication comes for free: two attachments with the same hash share one file. `crisol attachment-gc` deletes the files no attachment references any more.

## Reports

QWeb templates live in each module (`views/report_templates.xml`), as `ir.ui.view` records extended by `xpath` like any view, and render records to HTML inside the company's layout; `ir.actions.report` binds them to the Print menu. PDFs come from an optional `crisol-pdf` service (Chromium without a window) behind the `PdfEngine` interface, so the server stays one binary; many records print in a job. See `docs/13-reports.md`.

## Repository structure

```
crisol/
├── Cargo.toml                 # workspace
├── Makefile                   # toolchain in Docker
├── crates/
│   ├── crisol-core/            # metadata: values, fields, models, domains, module graph (no database)
│   ├── crisol-orm/             # registry, inheritance chains, Environment, set-based SQL, schema sync
│   ├── crisol-views/           # XML: tree, XPath, view inheritance, data files, expressions
│   ├── crisol-macros/          # #[model], #[extend], #[methods], #[api], #[override_of]
│   ├── crisol-loader/          # XML-only modules, ir.model.data, installation, resolved views
│   ├── crisol-jobs/            # job queue, workers, cron scheduler (docs/10-jobs.md)
│   ├── crisol-qweb/            # QWeb template engine (docs/13-reports.md)
│   ├── crisol-pdf/             # Chromium PDF engine over the DevTools protocol
│   ├── crisol-testkit/         # tests only: a database per test, cloned from template databases
│   └── crisol-cli/             # `crisol` binary: module-install, view, db-sync, inspect, bench
├── modules/
│   ├── base/                  # res.company, res.partner, ir.module.module, ir.model.data, ir.ui.view, ir.mail_server, ir.actions.report
│   ├── web/                   # report layouts and the Document Layout wizard (docs/13-reports.md)
│   ├── mail/                  # chatter: messages, followers, activities, mail queue (docs/11-messaging.md)
│   ├── auth_signup/           # invitations and password resets by email
│   ├── phone_validation/      # phone numbers per country, mail.thread.phone (docs/12-phone-sms-and-sign-in.md)
│   ├── sms/                   # SMS queue, templates and composer through a configured gateway
│   ├── auth_totp/             # two-factor authentication with an authenticator app
│   └── auth_totp_mail/        # 2FA by email when enforced, security emails, invitations
├── bench/                     # the same benchmark for Odoo (odoo shell)
└── docs/
```

`crisol-security` holds users, groups and permissions, `crisol-jobs` the job queue, the workers and the cron scheduler (`docs/10-jobs.md`), `crisol-qweb` the QWeb engine and `crisol-pdf` the Chromium PDF engine (`docs/13-reports.md`), `crisol-server` the HTTP API. Planned for the next phases: SSE and MCP in the server.

### Structure of a module

```
modules/sale/
├── Cargo.toml
├── manifest.toml              # name, version, dependencies, auto_install, data to load
├── src/
│   ├── lib.rs                 # impl Module for Sale
│   ├── models/
│   │   ├── sale_order.rs      # one model per file
│   │   └── sale_order_line.rs
│   └── services/
│       └── order_confirmation.rs
├── views/sale_order.xml
├── security/access.csv
├── data/sequences.csv
├── views/report_templates.xml # QWeb templates of the module's reports
├── i18n/                    # sale.pot, es.po, es_419.po... (docs/07-translations.md)
└── migrations/
    └── 1.1.0/pre.sql
```

`manifest.toml`:

```toml
name = "sale"
version = "1.0.0"
summary = "Quotations and sales orders"
depends = ["product", "tax"]
data = ["security/access.csv", "data/sequences.csv", "views/sale_order.xml"]
demo = ["demo/sale_order.csv"]
```

## Deployment

- Distroless Docker image with the static binary and the web client assets embedded (`rust-embed`). Goal: an image under 40 MB and under 80 MB of RAM at idle with the v1 modules.
- `docker compose up` with two services, `crisol` and `postgres`, and a third for PDF reports, `crisol-pdf` (`docker/crisol-pdf`), kept off the Internet.
- Configuration through environment variables or `crisol.toml`.

## Compilation and third-party modules

Rust has no stable dynamic code loading, so a module with logic is **compiled into the binary**. To keep that from being a barrier, there are three levels:

1. **Declarative modules (no compilation):** a folder with `manifest.toml`, fields and views in XML (`<model inherit="...">`, `<record model="ir.ui.view">` with `inherit_id` and `xpath`), and CSV files for permissions and data. They cover most customizations: new fields, views, menus, permissions and data. They are installed by copying the folder into `addons_path`.
2. **Rust modules:** workspace crates. A distribution is built with `crisol build --modules base,sale,stock,my_module`, which generates the `main.rs` with the module list and compiles it. Intended for CI (one Docker image per distribution).
3. **WASM modules (later phase):** WebAssembly components with wasmtime, for third-party logic that needs no recompilation and is isolated. The hooks API is designed from the start so it can be exposed to WASM.
