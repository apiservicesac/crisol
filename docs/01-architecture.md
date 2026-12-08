# 01 · Architecture

## Stack

| Layer | Choice | Why |
|---|---|---|
| Server language | Rust (edition 2024) | Low memory use, single binary, strong types for the domain |
| Async runtime | `tokio` | De facto standard |
| HTTP | `axum` | On top of tokio/hyper, simple, maintained by the tokio team |
| PostgreSQL | `sqlx` (driver and pool) with the ORM's own SQL builder (`crisol_orm::sql`) | `sqlx` provides pool, types and TLS; Crisol generates the ORM's dynamic SQL with parameters always bound and identifiers always quoted |
| Database | PostgreSQL 16 or later | The only supported database; `jsonb`, `ON CONFLICT`, `SKIP LOCKED` and `LISTEN/NOTIFY` are used |
| Decimals | `rust_decimal` ↔ `numeric` | No `f64` for money or quantities |
| Serialization | `serde`, `serde_json`, `toml` | |
| Logs and traces | `tracing` + optional OpenTelemetry | Every SQL query is recorded in a span with its duration |
| Passwords | `argon2` | |
| Reports | QWeb templates (`crisol-qweb`), printed by Paper Muncher, Odoo 20's engine, as a sandboxed process (`crisol-pdf`, behind `PdfEngine`) | Odoo's templates, inheritance and layouts; no wkhtmltopdf; the engine can be swapped (`docs/13-reports.md`) |
| Translations | `.po` files (gettext) in Odoo's format | Odoo translators and their files work unchanged (`docs/07-translations.md`) |
| Web client | Angular 22 (standalone, OnPush, zoneless) + TypeScript + Tailwind + Transloco, tested with Vitest | Strict typing end to end; attracts more contributors than a Rust/WASM frontend |

Every dependency is reviewed before it is added (age, usage, maintainers, security advisories) and pinned in `Cargo.lock` and `pnpm-lock.yaml`.

## Processes

There is a single `crisol` binary with subcommands:

```
crisol serve                    # --role all: HTTP + job workers + cron in the same process
crisol serve --role web         # HTTP only (to scale horizontally)
crisol serve --role worker      # background jobs and cron only
crisol module-install base,sale # installs or updates modules (syncs schema, loads data)
crisol db-sync --modules base   # creates or updates tables, never drops anything
crisol language-install es_PE   # activates languages and loads their terms
crisol user-password admin      # sets a user's password
crisol view base.view_partner_form  # prints a resolved view
crisol inspect --modules base   # prints the registry
crisol permission-import <dir>  # imports Odoo's ir.model.access.csv and ir.rule
crisol attachment-gc            # deletes stored files no attachment references
crisol bench                    # benchmark, built with the `bench` feature (`make bench`)
```

A small installation runs a single process. To scale, start several stateless `--role web` processes behind a load balancer and one or more `--role worker` processes. There are no in-memory sessions: sessions live in PostgreSQL (`auth.session`).

## One database per customer

- One database = one customer (as in Odoo). Inside it, multi-company is handled with `company_id`.
- For a SaaS, a pooler (pgdog or PgBouncer) routes by database name. This way one `crisol` process serves many databases, with one pool per database that is created on first use and closed when idle.
- The model registry is built once per **set of installed modules**, not per database: databases with the same modules share the in-memory registry.

A shared schema with `tenant_id` is ruled out for version 1. It complicates every index and query, and a light Rust process with a pool per database scales well to hundreds of databases per server.

## Request flow

```
HTTP (axum)
  └─ authentication (session cookie or API token)
      └─ RequestScope { Environment: transaction, user, companies, language, timezone, permissions, services }
          └─ generic API  /api/v1/models/{model}/{op}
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

QWeb templates live in each module (`views/report_templates.xml`), as `ir.ui.view` records extended by `xpath` like any view, and render records to HTML inside the company's layout; `ir.actions.report` binds them to the Print menu. PDFs come from Paper Muncher, a program installed beside the binary as Odoo does, run once per document behind the `PdfEngine` interface; many records print in a job. See `docs/13-reports.md`.

## Repository structure

```
crisol/
├── Cargo.toml                    # workspace; every dependency version in [workspace.dependencies]
├── Makefile                      # toolchain in Docker
├── crates/
│   ├── crisol-core/              # metadata, no database: values (Value::from_json), fields, models,
│   │                             # domains, ModuleManifest (manifest.toml), BoxFuture, LanguageChain,
│   │                             # GroupExpression, BaseGroups, ServerDateFormat
│   ├── crisol-transport/         # the outside world, no database: HttpClient and its egress policy,
│   │                             # SmtpDelivery, PdfMerger, ImageProcessor, MimeSniffer, DeliveryFailure
│   ├── crisol-expression/        # the Python subset of views, QWeb and Odoo domains: lexer, parser,
│   │                             # syntax tree (Expression, displayed back as Python)
│   ├── crisol-views/             # XML: xml/, xpath/, inheritance/, expressions/, data_files/
│   ├── crisol-qweb/              # QWeb engine: expressions/, templates/, rendering/, values/
│   ├── crisol-orm/               # registry and its extension points (observers, view processors,
│   │                             # routes, precision provider), Environment (as_superuser, reference,
│   │                             # EnvironmentContext, EnvironmentServices), set-based SQL, schema sync;
│   │                             # `sql` is its only public module (raw SQL for the kernel)
│   ├── crisol-macros/            # #[model], #[extend], #[methods], #[module(manifest = "manifest.toml")]
│   ├── crisol-security/          # authentication/, permissions/, grants/, users/; SecuritySchema
│   ├── crisol-jobs/              # models/ (crisol.job, ir.cron, ir.cron.trigger), queue/, cron/, workers/
│   ├── crisol-loader/            # install/ (migrations, reflection), data/, identifiers/, translations/,
│   │                             # views/, odoo_import/
│   ├── crisol-pdf/               # Paper Muncher PDF engine (a sandboxed process)
│   ├── crisol-server/            # HTTP only: endpoints/, requests/, responses/, views/, content/, http/
│   ├── crisol-cli/               # `crisol` binary: one ModuleCatalog; bench behind the `bench` feature
│   ├── crisol-testkit/           # tests only: a database per test, cloned from templates (no module)
│   └── crisol-test-fixtures/     # tests only: the «sales» example module the ORM and macro tests share
├── modules/
│   ├── base/                     # models/ and services/ by domain (partners, companies, currencies,
│   │                             # countries, languages, users, permissions, ir_model, ir_ui, automation,
│   │                             # attachments, settings, mail_servers, reports, sequences, modules,
│   │                             # qweb, views), jobs/
│   ├── web/  mail/  auth_signup/  phone_validation/  sms/  auth_totp/  auth_totp_mail/  l10n_pe/
├── bench/                        # budgets of `crisol bench` and the same benchmark for Odoo
└── docs/
```

### Dependency rules

```
crisol-expression ◄── crisol-views ◄── crisol-qweb      (crisol-loader reads Odoo domains with it)
crisol-core ◄── crisol-transport
     ▲   ▲
     │   └──── crisol-views ◄── crisol-qweb
     │               ▲
crisol-orm ──────────┘ (views: arch processors)      crisol-macros (proc-macro, reads manifests)
     ▲
crisol-security ◄── crisol-jobs        crisol-loader        crisol-pdf
     ▲                   ▲                  ▲
     └──── modules (base ◄── web, mail ◄── …) ─┘
                         ▲
crisol-server (security, loader, orm; never a module) ◄── crisol-cli (composition root: every crate and module)
```

- **The kernel does not know `base`.** No crate under `crates/` depends on a module (`crisol-testkit` included); tests that need `base` list it as their own dev-dependency. Where kernel SQL must touch a table `base` declares, the crate owns the model (`crisol-jobs` declares `crisol.job` and `ir.cron`; base registers them and adds its relations with `#[extend]`) or names the table through a checked contract (`SecuritySchema`, tested against base's registry).
- **`base` holds no infrastructure.** HTTP, SMTP, PDF merging, images and MIME live in `crisol-transport`; `base` reads its settings (`MailServerSettings`) and calls it.
- **The server only transports.** Business rules of modules reach requests through registry extension points: record observers (language activation, the chatter), view processors (tax ID label, address format), sign-in observers (`web.base.url`) and module routes (`ModuleRoute`: signup links, the second factor; `docs/03-api.md`). The server keeps authentication, sessions and cookies, attempt limits, (de)serialization and the generic endpoints.
- **Modules depend on modules through their crates** (`crisol-module-mail` depends on `crisol-module-base`) and name each other's models with `Model::NAME`.

### Folder conventions

- One type per file, named after the type; a folder groups the files of one concern and its `mod.rs` only declares and re-exports.
- A crate's `lib.rs` re-exports its API from the root: other crates write `crisol_loader::ModuleInstaller`, never `crisol_loader::install::...`.
- Modules: `src/models/<domain>/`, `src/services/<domain>/`, `src/jobs/`, `src/routes/`, `src/migrations/`; the data, views, security and i18n files next to `src/`, declared in `manifest.toml`.
- Crate-internal items are `pub(crate)`; the workspace warns on `unreachable_pub`.

### Structure of a module

A future `sale` module:

```
modules/sale/
├── Cargo.toml                    # crisol-core, -orm, -macros, crisol-module-base, crisol-module-mail
├── manifest.toml                 # the one declaration of the module
├── src/
│   ├── lib.rs                    # pub mod models; pub mod services; pub mod jobs; pub use SaleModule;
│   ├── sale_module.rs            # #[module(manifest = "manifest.toml")] impl Module: register() only
│   ├── models/
│   │   ├── orders/
│   │   │   ├── sale_order.rs     # #[model(name = "sale.order", inherit = "mail.thread")]
│   │   │   └── sale_order_line.rs
│   │   └── partners/
│   │       └── partner_sale.rs   # #[extend(model = "res.partner")]
│   ├── services/
│   │   └── orders/
│   │       ├── order_confirmation.rs  # confirm: ORM + sequence + message
│   │       └── order_amounts.rs       # FieldComputer of the totals
│   ├── jobs/
│   │   └── send_quotation.rs     # impl JobHandler { fn name() -> "sale.send_quotation" }
│   ├── migrations/
│   │   └── rename_order_note.rs  # impl ModuleMigration (docs/14-migrations.md)
│   ├── routes/
│   │   └── portal_order_route.rs # impl ModuleRoute, when the module adds HTTP endpoints
│   └── views/
│       └── order_view_processor.rs    # impl ViewProcessor, when views need it
├── data/  views/  security/  report/
└── i18n/                         # sale.pot, es.po, es_419.po... (docs/07-translations.md)
```

`manifest.toml`, read at compile time by `#[module]` (and at run time for declarative modules):

```toml
name = "sale"
version = "1.0.0"
summary = "Quotations and sales orders"
shortdesc = "Sales"
category = "Sales/Sales"
license = "Other OSI approved licence"
icon = "shopping-cart"
application = true
depends = ["base", "mail"]
data = [
    "security/sale_security.xml",
    "data/ir_sequence_data.xml",
    "views/sale_order_views.xml",
    "views/sale_menus.xml",
]
```

`sale_module.rs` keeps only what Rust must say; the manifest, data files and translation files (every `.po`/`.pot` of `i18n/`) are generated from the manifest and the folder:

```rust
pub struct SaleModule;

#[module(manifest = "manifest.toml")]
impl Module for SaleModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(SaleOrder::definition());
        registry.model(SaleOrderLine::definition());
        registry.extend(PartnerSale::extension());
        SaleOrder::register_methods(registry);
        registry.job(SendQuotation);
    }
}
```

## Deployment

- Distroless Docker image with the static binary and the built web client (`crisol serve --web-dir`). Goal: an image under 40 MB and under 80 MB of RAM at idle with the v1 modules.
- `docker compose up` with two services, `crisol` and `postgres`; the `crisol` image also installs Paper Muncher's package, which prints PDF reports.
- Configuration through environment variables or `crisol.toml`.

## Compilation and third-party modules

Rust has no stable dynamic code loading, so a module with logic is **compiled into the binary**. To keep that from being a barrier, there are three levels:

1. **Declarative modules (no compilation):** a folder with `manifest.toml`, fields and views in XML (`<model inherit="...">`, `<record model="ir.ui.view">` with `inherit_id` and `xpath`), and CSV files for permissions and data. They cover most customizations: new fields, views, menus, permissions and data. They are installed by copying the folder into `addons_path`.
2. **Rust modules:** workspace crates, listed in the CLI's `ModuleCatalog` and compiled into the binary (one Docker image per distribution).
3. **WASM modules (later phase):** WebAssembly components with wasmtime, for third-party logic that needs no recompilation and is isolated. The hooks API is designed from the start so it can be exposed to WASM.
