# 01 · Architecture

## Stack

| Layer | Choice | Why |
|---|---|---|
| Server language | Rust (edition 2024) | Low memory use, single binary, strong types for the domain |
| Async runtime | `tokio` | De facto standard |
| HTTP | `axum` | On top of tokio/hyper, simple, maintained by the tokio team |
| PostgreSQL | `sqlx` (driver and pool) with the ORM's own SQL builder (`crisol_orm::sql`) | `sqlx` provides pool, types and TLS; Crisol generates the ORM's dynamic SQL with parameters always bound and identifiers always quoted |
| Database | PostgreSQL 16 or later (17 in development and CI) | The only supported database; `jsonb`, `ON CONFLICT`, `SKIP LOCKED`, advisory locks and `pg_trgm` are used |
| Decimals | `rust_decimal` ↔ `numeric` | No `f64` for money or quantities |
| Serialization | `serde`, `serde_json`, `toml` | |
| Outgoing HTTP and mail | `reqwest` and `lettre` over `rustls`, behind `crisol-transport`'s `HttpClient` and `SmtpDelivery` | One egress policy (`EgressPolicy`): only public addresses unless `--allow-private-egress` |
| Logs | `tracing`, filtered with `RUST_LOG` | Every SQL statement is logged at `debug` level (`RUST_LOG=crisol_orm=debug`) |
| Passwords | `argon2` | |
| Reports | QWeb templates (`crisol-qweb`), printed by Paper Muncher, the engine, as a sandboxed process (`crisol-pdf`, behind `PdfEngine`) | The templates, inheritance and layouts; no wkhtmltopdf; the engine can be swapped (`docs/13-reports.md`) |
| Translations | `.po` files (gettext) in the format | translation files of the same format work unchanged (`docs/07-translations.md`) |
| Web client | Angular 22 (standalone, OnPush, zoneless) + TypeScript + Tailwind + Transloco, tested with Vitest | Strict typing end to end; attracts more contributors than a Rust/WASM frontend |

Every dependency is reviewed before it is added (age, usage, maintainers, security advisories) and pinned in `Cargo.lock` and `pnpm-lock.yaml`.

## Overview

```mermaid
flowchart LR
    browser["Browser: Angular client<br/>(web/dist)"] -- "JSON /api/v1" --> web
    programs["Programs<br/>(API key)"] -- "JSON /api/v1" --> web
    subgraph process["crisol serve (one binary)"]
        web["HTTP: crisol-server<br/>sessions, generic endpoints,<br/>module routes"]
        workers["Job workers and scheduler<br/>crisol-jobs"]
        registry["Registry of the installed modules<br/>crisol-orm: models, methods, observers,<br/>view processors, routes, job handlers"]
        web --> registry
        workers --> registry
    end
    registry -- "set-based SQL,<br/>one transaction per request or job" --> pg[("PostgreSQL<br/>one database")]
    registry -- "contents by SHA-256" --> files[("Filestore<br/>filestore/(database name)")]
    registry -- "HTML over a pipe" --> pm["paper-muncher<br/>one sandboxed process per PDF"]
    registry -- "EgressPolicy" --> outside["SMTP, SMS gateways,<br/>RUC/DNI lookups"]
```

A request or a job opens a transaction on the database, runs model code from the registry of the installed modules, and commits; everything else (sending mail or SMS, printing many PDFs) is a job queued in that transaction and run by a worker after the commit. `--role web` and `--role worker` split the two halves into separate processes.

## Processes

There is a single `crisol` binary with subcommands:

```
crisol serve                         # --role all: HTTP + job workers + scheduler in the same process
crisol serve --role web              # HTTP only (to scale horizontally)
crisol serve --role worker           # background jobs and scheduled actions only
crisol module-install base,mail      # installs or updates modules (schema, data, translations, migrations)
crisol db-sync --modules base        # creates or updates tables only, never drops anything
crisol language-install es_PE        # activates languages and loads their terms
crisol user-password admin           # sets a user's password, read from CRISOL_PASSWORD
crisol i18n-export base [--lang es]  # prints a module's .pot (or a language's .po), without a database
crisol view base.view_partner_form   # prints a view with every extension applied
crisol inspect res.partner           # prints a model, or a method chain (res.partner.archive)
crisol permission-import --module m files...  # imports ir.model.access.csv, ir.rule and ir.access files
crisol attachment-gc                 # deletes stored files no attachment references
crisol bench                         # benchmark, built with the `bench` feature (`make bench`)
```

A small installation runs a single process. To scale, start several stateless `--role web` processes behind a load balancer and one or more `--role worker` processes. There are no in-memory sessions: sessions live in PostgreSQL (`auth.session`). The sign-in attempt limits are kept in each process's memory, so behind several web processes each counts its own.

## One database per customer

- One database = one customer. Inside it, multi-company is handled with `company_id`.
- A `crisol serve` process serves one database (`--database-url`, `DATABASE_URL`) with one pool (`--db-pool-size`). Several customers on one server run one process (or one set of web and worker processes) per database, each behind its host name; the binary and the web client are shared.
- The registry is built from the modules installed in the database (`ir.module.module`) when the process starts, and rebuilt in place when the settings or Apps install or uninstall modules (`RegistryHandle`).

A shared schema with `tenant_id` is ruled out for version 1: it complicates every index and query. Serving many databases from one process (one pool per database, registries shared between databases with the same modules) is possible later without changing modules.

## Request flow

```mermaid
flowchart TD
    request["HTTP request"] --> layers["SecurityHeaders · ForwardedHeaders (--trusted-proxies) · CrossSiteGuard"]
    layers --> routing{"route"}
    routing -- "/api/v1/models/{model}/{operation}<br/>menus, views, files, reports" --> scope["RequestScope: session cookie or Bearer key,<br/>user, companies, language, permission policy,<br/>X-Crisol-Simulate-User"]
    routing -- "fallback: a module's ModuleRoute<br/>(/auth/signup, /session/mfa)" --> moduleroute["ModuleRouteEndpoints: attempt limits,<br/>pending session, runs as the superuser"]
    scope --> environment["Environment: one transaction (READ COMMITTED)"]
    moduleroute --> environment
    environment --> orm["ORM: grants and company rule → domain → SQL<br/>method override chain (modules in dependency order)<br/>record observers (chatter, tracking)"]
    orm --> commit["COMMIT (or ROLLBACK)"]
    commit --> after["After the commit: queued jobs become visible to the workers;<br/>module installs requested by a method run"]
```

- **One transaction per request, at `READ COMMITTED`.** Locks are explicit (`FOR UPDATE`) only in the operations that need them (numbering, stock reservations). The whole request is not retried.
- **Nothing sent from inside the transaction:** emails, SMS and reports of many records are queued as jobs and run after the commit (outbox pattern: the job is inserted in the same transaction and runs only if the commit happened). Only calls whose answer the user waits for, such as the RUC/DNI lookup of `l10n_pe` or Test Connection, reach another service during a request.

## Background jobs and cron

- `crisol.job` table in PostgreSQL. Workers take jobs with `SELECT … FOR UPDATE SKIP LOCKED`, with retries using increasing wait times and a maximum number of attempts; the jobs of dead workers are recovered after their lease.
- Scheduled actions are `ir.cron` rows that generate jobs; the same locking mechanism prevents double runs with several workers.
- Each module registers its handlers by name (`mail.process_email_queue`, `sms.process_queue`, a future `sale.send_quotation`). See `docs/10-jobs.md`.

## Real time

PostgreSQL `LISTEN/NOTIFY` → the HTTP process → a WebSocket to the browser (`GET /api/v1/websocket`). Redis is not needed. The `bus` module stores each notification in `bus.bus` and calls `pg_notify('crisol_bus', …)` in the same statement and transaction (`BusNotifier`), so a notification exists only if its change is committed. The server knows no model: it reads through the `BusBackend` contract the module registers (`crisol-hooks`), with one `PgListener` per process that also checks for new rows every two seconds, and fans them out to the open sockets. A socket listens to the user's own channels (`res.users:<id>`, `res.partner:<id>`, given by the backend) and to the record channels it asks for (`record:<model>:<id>`), each checked by reading the record as that user; on (re)subscribing it gets what it missed after the last id it saw. WebSocket rather than Server-Sent Events because the client changes its subscriptions as the user moves between records. The handshake goes through the same cross-site guard as the writes, so another site cannot open a socket with the user's cookie. The web client (`core/bus/busService.ts`) reconnects with a growing delay; the chatter, the inbox and the activity menu refresh on its events and only poll every five minutes as a fallback (`docs/11-messaging.md`). The `bus.cleanup` job drops notifications older than an hour.

## Attachments

- Binaries are never stored in the database. `ir.attachment` stores the metadata (and, links binary and image fields to their record through `res_field`), and the content goes to content-addressed storage (SHA-256 hash): local disk (`filestore/<database>`) or S3-compatible later, behind the `AttachmentStore` trait.
- Deduplication comes for free: two attachments with the same hash share one file. `crisol attachment-gc` deletes the files no attachment references any more.

## Reports and the PDF engine

QWeb templates live in each module (`report/*.xml` or `views/*.xml`), as `ir.ui.view` records extended by `xpath` like any view, and render records to HTML inside the company's layout (`web.external_layout`); `ir.actions.report` binds them to the Print menu. `crisol-qweb` evaluates the templates' Python expressions through `crisol-expression`, without Python.

```mermaid
flowchart LR
    print["Print (POST /api/v1/reports/print)"] --> renderer["ReportRenderer (base):<br/>the print operation, QWeb to HTML"]
    renderer -- "20 records or fewer" --> engine["PdfEngine (crisol-hooks)"]
    renderer -- "more: base.report_render_batch job" --> job["worker"] --> engine
    engine --> paper["PaperMuncherPdfEngine (crisol-pdf):<br/>paper-muncher --sandboxed, one process per document,<br/>body, header and footer over its pipe"]
    paper --> merge["PdfMerger (crisol-transport) joins the PDFs"]
```

Paper Muncher, the own engine, is a program installed beside the binary (its Debian package installs `/opt/paper-muncher`; the toolchain image carries it). Without it the server keeps running and prints HTML only. See `docs/13-reports.md`.

## Web client

An Angular application (`web/`) built into `web/dist` and served by `crisol serve --web-dir`. It knows no model: it draws every screen from the server's menus, actions, field metadata and view archs.

```mermaid
flowchart BT
    core["core: API client, actions, arch reading,<br/>formats, registries, router, session"]
    design["design: presentational components,<br/>tokens and the dark theme"]
    views["views: list, kanban, form, search,<br/>settings, dialogs"]
    shell["shell: navbar, systray, home, command palette"]
    addons["addons: base, mail (chatter, inbox, activities);<br/>one per server module with screens"]
    pages["pages: login, home, action stack,<br/>design catalog"]
    core --> design --> views --> shell --> addons --> pages
```

Each layer imports only the ones below it (ESLint enforces it). An addon registers its field widgets, view types, settings widgets, systray items and routes in the registries of `core/registry`, named after its server module, so they show only while that module is installed (the session's `modules`). The design tokens are the only colors; the dark theme gives them other values. The design catalog (`/crisol/design-catalog`, developer mode) draws every component in each state on sample data, and the e2e suite compares it with screenshots. See `web/README.md`.

## Repository structure

```
crisol/
├── Cargo.toml                    # workspace; every dependency version in [workspace.dependencies]
├── Makefile                      # toolchain in Docker
├── crates/
│   ├── crisol-core/              # metadata, no database: values (Value::from_json), fields, models,
│   │                             # domains, ModuleManifest (manifest.toml), ExternalIdentifier, BoxFuture,
│   │                             # LanguageChain, GroupExpression, ServerDateFormat
│   ├── crisol-transport/         # the outside world, no database: HttpClient and its egress policy,
│   │                             # SmtpDelivery, PdfMerger, ImageProcessor, MimeSniffer, DeliveryFailure
│   ├── crisol-expression/        # the Python subset of views, QWeb and domains: lexer, parser,
│   │                             # syntax tree (Expression, displayed back as Python)
│   ├── crisol-views/             # XML: xml/, xpath/, inheritance/, expressions/, data_files/
│   ├── crisol-qweb/              # QWeb engine: expressions/, templates/, rendering/, values/
│   ├── crisol-orm/               # registry and its extension points (observers, view processors,
│   │                             # precision provider, typed services), Environment (as_superuser, reference,
│   │                             # EnvironmentContext, EnvironmentServices), set-based SQL, schema sync,
│   │                             # ir.model.data (external_identifiers/), ir.attachment (attachments/);
│   │                             # `sql` is its only public module (raw SQL for the kernel)
│   ├── crisol-hooks/             # what modules plug into the server and the workers: route/ (ModuleRoute,
│   │                             # Routes), job/ (JobHandler, JobHandlers), pdf/ (PdfEngine, PdfEngines)
│   ├── crisol-macros/            # #[model], #[extend], #[methods], #[module(manifest = "manifest.toml")]
│   ├── crisol-security/          # models/ (auth.session, crisol.grant, crisol.field.access,
│   │                             # crisol.permission.state), authentication/, permissions/, grants/,
│   │                             # users/, identity/ (IdentityProvider); SecuritySchema
│   ├── crisol-jobs/              # models/ (crisol.job, ir.cron, ir.cron.trigger), queue/, cron/, workers/
│   ├── crisol-loader/            # models/ (ir.model*, ir.module.*, ir.ui.view, res.lang), install/
│   │                             # (migrations, reflection, pending modules), data/, identifiers/,
│   │                             # translations/, views/, permission_import/
│   ├── crisol-pdf/               # Paper Muncher PDF engine (a sandboxed process)
│   ├── crisol-server/            # HTTP only: endpoints/, requests/, responses/, views/, content/, http/,
│   │                             # openapi/ (OpenApiDocument)
│   ├── crisol-cli/               # `crisol` binary: one ModuleCatalog; bench behind the `bench` feature
│   ├── crisol-testkit/           # tests only: a database per test, cloned from templates named after
│   │                             # a fingerprint of the sources (SourceFingerprint); QueryBudget, SmtpCatcher
│   └── crisol-test-fixtures/     # tests only: the «sales» example module (test.partner, test.company, sale.order) the ORM and macro tests share
├── modules/
│   ├── base/                     # models/ and services/ by domain (partners, companies, currencies,
│   │                             # countries, languages, users, permissions, precisions, ir_ui, automation,
│   │                             # attachments, settings, mail_servers, reports, sequences, modules,
│   │                             # qweb, views), jobs/
│   ├── web/  mail/  auth_signup/  phone_validation/  sms/  auth_totp/  auth_totp_mail/  l10n_pe/
├── web/                          # the Angular client (web/README.md), its Vitest specs and Playwright e2e/
├── docker/toolchain/             # the Rust image with Paper Muncher that make and the CI run in
├── .github/workflows/ci.yml      # lint, tests, web checks, e2e, dependency audits, query budgets
├── bench/                        # budgets of `crisol bench`
└── docs/
```

### Dependency rules

An arrow goes from a crate to what it depends on:

```mermaid
flowchart BT
    core["crisol-core<br/>metadata, values, domains, manifests"]
    expression["crisol-expression<br/>Python subset of views and QWeb"]
    transport["crisol-transport<br/>HTTP, SMTP, PDF merging, images"]
    views["crisol-views<br/>XML, XPath, inheritance"]
    qweb["crisol-qweb"]
    orm["crisol-orm<br/>registry, Environment, SQL"]
    hooks["crisol-hooks<br/>routes, jobs, PDF engine"]
    macros["crisol-macros"]
    security["crisol-security"]
    jobs["crisol-jobs"]
    loader["crisol-loader"]
    pdf["crisol-pdf"]
    server["crisol-server"]
    modules["modules: base ◄ web, mail ◄ auth_signup, sms…"]
    cli["crisol-cli: the crisol binary"]
    transport --> core
    views --> expression
    qweb --> core & expression & views
    macros --> core
    orm --> core & transport & views & macros
    hooks --> orm
    security --> orm & macros
    jobs --> orm & hooks & security & macros
    loader --> orm & views & expression & security & macros
    pdf --> hooks
    server --> security & loader & orm & hooks & transport
    modules --> orm & hooks & macros & security & jobs & loader & qweb & transport
    cli --> server & loader & jobs & pdf & modules
```


- **The kernel does not know `base`.** No crate under `crates/` depends on a module (`crisol-testkit` included); tests that need `base` list it as their own dev-dependency. Where kernel SQL must touch a table `base` declares, the crate owns the model (the table below); the columns `base` adds to those models and kernel SQL reads are listed in `SecuritySchema`, which base's tests check against its registry.
- **The kernel asks for capabilities, not groups.** Where the server needs a kind of user (who may upload files the browser runs, which group only counts in developer mode), it asks for a `Capability` (`SettingsAdmin`, `DeveloperMode`) and the group a module mapped to it (`Capabilities::register`; base maps its administrators and Technical Features groups, which stay in `BaseGroups` inside base).
- **Users come from a provider.** `crisol-security` knows no user model: it asks the `IdentityProvider` a module registers (`Identities::register`; base registers `UserIdentity`) for credentials, the password hash, the context of a user (name, language, companies, groups), their groups with the permission generation, the live user of a session and the holder of an API key. The kernel keeps hashing, session tokens, attempt limits, the second factor's pending sessions and the checks on an API key's expiry and scope. What happens when a session opens or is used (devices, `web.base.url`) are `SessionObserver`s modules register (`SessionObservers::register`).
- **The kernel declares the models it cannot work without**, each in the crate that reads and writes it. `base` registers them, so their records and translations belong to `base`, and adds with `#[extend]` the fields that point at its own models or that the kernel never reads.

  | Crate | Models | What `base` adds |
  |---|---|---|
  | `crisol-orm` | `ir.model.data` (`ExternalIdentifierRecord`), `ir.attachment` (`Attachment`) | company, description and access token of an attachment |
  | `crisol-loader` | `ir.model`, `ir.model.fields`, `ir.model.fields.selection` (`ReflectedModel`, `ReflectedField`, `ReflectedSelection`), `ir.module.module`, its dependencies and categories (`InstalledModule`, `ModuleDependency`, `ModuleCategory`), `ir.ui.view` (`View`), `res.lang` (`Language`) | The field access entries of a field, the buttons of a module, the date, time and number formats of a language |
  | `crisol-security` | `auth.session` (`Session`), `crisol.grant` (`Grant`), `crisol.field.access` (`FieldPermission`), `crisol.permission.state` (`PermissionState`) | The user of a session; the group and the user of a permission |
  | `crisol-jobs` | `crisol.job`, `ir.cron`, `ir.cron.trigger` (`Job`, `Cron`, `CronTrigger`) | The user they run as, the model of a scheduled action |

- **A guard keeps module names out of the kernel.** `crates/crisol-cli/tests/integration/module_literal_guard_test.rs` reads every string literal of `crates/*/src` and fails on a word that belongs to a module: a model a module declares (`res.partner`), its table (`res_partner`, `res_groups_users_rel`) or anything under a module's namespace (`base.group_user`, `web.base.url`). The models the kernel crates declare are exempt; the same test lists them, so a new one is a decision. The words the kernel still spells are listed in `module_literal_allowlist.txt` next to the test; the list only shrinks, and an entry the code no longer needs fails until it is removed (`make snapshots` lowers it).
- **`base` holds no infrastructure.** HTTP, SMTP, PDF merging, images and MIME live in `crisol-transport`; `base` reads its settings (`MailServerSettings`) and calls it.
- **The server only transports.** Business rules of modules reach requests through registry extension points: record observers (language activation, the chatter), view processors (tax ID label, address format), session observers (devices, `web.base.url`) and module routes (`ModuleRoute`: signup links, the second factor; `docs/03-api.md`). The server keeps authentication, sessions and cookies, attempt limits, (de)serialization and the generic endpoints.
- **Modules depend on modules through their crates** (`crisol-module-mail` depends on `crisol-module-base`) and name each other's models with `Model::NAME`.

### Folder conventions

- One type per file, named after the type; a folder groups the files of one concern and its `mod.rs` only declares and re-exports.
- A crate's `lib.rs` re-exports its API from the root: other crates write `crisol_loader::ModuleInstaller`, never `crisol_loader::install::...`.
- Modules: `src/models/<domain>/`, `src/services/<domain>/`, `src/jobs/`, `src/routes/`, `src/migrations/`; the data, views, security and i18n files next to `src/`, declared in `manifest.toml`.
- Crate-internal items are `pub(crate)`; the workspace warns on `unreachable_pub`.

### Structure of a module

`docs/15-writing-a-module.md` builds one step by step. A future `sale` module:

```
modules/sale/
├── Cargo.toml                    # crisol-core, -orm, -macros, crisol-module-base, crisol-module-mail
├── manifest.toml                 # the one declaration of the module
├── src/
│   ├── lib.rs                    # pub mod models; pub mod services; pub mod jobs; pub use SaleModule;
│   ├── sale_module.rs            # #[module(manifest = "manifest.toml")] impl Module: register() only
│   ├── models/
│   │   ├── orders/
│   │   │   ├── sale_order.rs     # #[model(name = "sale.order", inherit = MailThread::NAME)]
│   │   │   └── sale_order_line.rs
│   │   └── partners/
│   │       └── partner_sale.rs   # #[extend(model = Partner::NAME)]
│   ├── services/
│   │   ├── orders/
│   │   │   ├── order_confirmation.rs  # confirm: ORM + sequence + message
│   │   │   └── order_amounts.rs       # FieldComputer of the totals
│   │   └── views/
│   │       └── order_view_processor.rs  # impl ViewProcessor, when views need it
│   ├── jobs/
│   │   └── send_quotation.rs     # impl JobHandler { fn name() -> "sale.send_quotation" }
│   ├── migrations/
│   │   └── rename_order_note.rs  # impl ModuleMigration (docs/14-migrations.md)
│   └── routes/
│       └── portal_order_route.rs # impl ModuleRoute, when the module adds HTTP endpoints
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
        JobHandlers::register(registry, SendQuotation);
    }
}
```

The crate is then listed in the root `Cargo.toml` (`members` and `[workspace.dependencies]`), in `crates/crisol-cli/Cargo.toml` and in `ModuleCatalog` (`crates/crisol-cli/src/module_catalog.rs`), so the binary carries it.

## Configuration and deployment

There is no published image yet. A deployment is the release `crisol` binary (`make release`: `cargo build --release -p crisol-cli`), the built web client (`web/dist`), Paper Muncher's package for PDFs, and PostgreSQL; `crisol module-install` prepares the database and `crisol serve` runs it behind an HTTPS reverse proxy. Every option of `crisol serve` has an environment variable:

| Variable | Option | |
|---|---|---|
| `DATABASE_URL` | `--database-url` | The database (global option of every command) |
| `CRISOL_ADDONS_PATH` | `--addons-path` | folder of XML-only modules |
| `CRISOL_FILESTORE` | `--filestore` | attachment contents, `filestore/<database>` by default |
| `CRISOL_ROLE` | `--role` | `web`, `worker` or `all` |
| `CRISOL_TRUSTED_PROXIES` | `--trusted-proxies` | proxies whose `X-Forwarded-*` headers are believed (loopback by default) |
| `CRISOL_ALLOW_PRIVATE_EGRESS` | `--allow-private-egress` | let SMTP, SMS and lookups reach private addresses |
| `CRISOL_MAX_UPLOAD_SIZE` | `--max-upload-size` | largest upload, in bytes (128 MiB) |
| `CRISOL_JOB_WORKERS`, `CRISOL_JOB_TIMEOUT` | `--job-workers`, `--job-timeout` | jobs at once (2) and longest run (900 s) |
| `CRISOL_DB_POOL_SIZE`, `CRISOL_DB_ACQUIRE_TIMEOUT` | `--db-pool-size`, `--db-acquire-timeout` | connections (16) and wait for one (30 s) |
| `CRISOL_PDF_ENGINE`, `CRISOL_PAPER_MUNCHER_PATH` | `--pdf-engine`, `--paper-muncher-path` | `paper-muncher` or `none`, and where the program is |
| `CRISOL_PASSWORD` | | The password `crisol user-password` sets |
| `RUST_LOG` | | log filter (`info`, `crisol_orm=debug`) |

`--insecure-cookie` (no `Secure` cookies, no HSTS) is for local development only. A backup is a `pg_dump` of the database plus its filestore folder.

## Compilation and third-party modules

Rust has no stable dynamic code loading, so a module with logic is **compiled into the binary**. To keep that from being a barrier, there are three levels:

1. **Declarative modules (no compilation):** a folder with `manifest.toml`, fields and views in XML (`<model inherit="...">`, `<record model="ir.ui.view">` with `inherit_id` and `xpath`), permissions as `crisol.grant` records (or the `ir.model.access.csv`), and data in XML or CSV. They cover most customizations: new fields, views, menus, permissions and data. They are installed by putting the folder in the addons path (`--addons-path`, `CRISOL_ADDONS_PATH`); the loader's tests use one (`crates/crisol-loader/tests/fixtures/addons/partner_note`).
2. **Rust modules:** workspace crates, listed in the CLI's `ModuleCatalog` and compiled into the binary (`docs/15-writing-a-module.md`).
3. **WASM modules (later phase):** WebAssembly components with wasmtime, for third-party logic that needs no recompilation and is isolated. The hooks API is designed from the start so it can be exposed to WASM.
