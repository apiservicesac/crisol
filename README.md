# Crisol ERP

Open source ERP written in Rust. It is modular and inheritable, but it accesses the database in a predictable way, installs as a single binary plus PostgreSQL, and hides no magic.

## Principles

1. **Familiar.** Named models (`sale.order`), model inheritance, methods and views, a manifest per module (`manifest.toml`), XML views and data, permissions that import the `ir.model.access.csv` and `ir.rule`, and `.po` translations.
2. **Performance by design.** All data access is translated to set-based SQL, with no implicit recompute cascades and no arbitrary access rules converted to SQL.
3. **Lightweight.** One binary (`crisol`) and PostgreSQL, with the Paper Muncher installed beside it for PDF reports. No wkhtmltopdf, no browser, no Redis and no message broker in version 1.
4. **Explicit control.** Every extension goes through a declared point, and the inheritance order is set by the dependency graph, never by import order or the linker.
5. **Simple.** A feature that exists only for historical reasons and that almost nobody uses is not added.

## Quick start

You need Git, GNU Make and Docker; nothing else is installed on the host. Every command below runs in a container: the Rust toolchain image (`crisol-toolchain`, built from `docker/toolchain` on first use), `node:24` for the web client and `postgres:17` for the database.

```
git clone <repository> crisol && cd crisol
make db-up                                     # PostgreSQL 17 on 127.0.0.1:55432 (container crisol-dev-postgres)
make db-create                                 # the database DATABASE, `crisol` by default
make crisol ARGS="module-install base,mail"    # builds the crisol binary and installs the modules
CRISOL_PASSWORD='choose-a-password' make crisol ARGS="user-password admin"
make web-install && make web-build             # the web client, built into web/dist
make serve                                     # API, web client and job workers on http://127.0.0.1:8090
```

Open http://127.0.0.1:8090 and sign in as `admin` with the password you chose. The first `make crisol` compiles the workspace (several minutes); later runs reuse `target/`.

- **The database.** `DATABASE` names the database every `make crisol` and `make serve` works on, so another one is `make db-create DATABASE=mine`, `make crisol DATABASE=mine ARGS="module-install base"` and `make serve DATABASE=mine`; `SERVER_PORT` moves the server (`make serve SERVER_PORT=8190`). The admin user has no password until `user-password` sets one (`CRISOL_PASSWORD`, which the Makefile passes into the container).
- **More modules and languages.** `make crisol ARGS="module-install l10n_pe"` adds Peru's localization (any module of `modules/`; installing again updates); `make crisol ARGS="language-install es_PE"` activates Spanish (Peru), and each user picks their language in My Preferences. `make crisol ARGS="--help"` lists every command.
- **PDF reports.** The toolchain image carries Paper Muncher, the HTML to PDF engine (`docs/13-reports.md`), installed from its release package in `/opt/paper-muncher`, so `make serve` prints PDFs with nothing else to install. Outside the image, install its package beside `crisol` or reports print as HTML only.
- **Local cookies.** `make serve` passes `--insecure-cookie`: session cookies without `Secure` and no HSTS, because the dev server speaks plain HTTP. It listens on loopback only (`SERVER_HOST`); never expose it.
- **Private services.** Outgoing connections (SMTP, SMS gateways, the RUC/DNI lookup) reach only public addresses. To try them against a service on your machine or network, such as a local mail catcher, start the server with `make serve ARGS="--allow-private-egress"`.
- **The web client while you change it.** `make web-dev` serves it with live reload on http://127.0.0.1:5190, proxying `/api` to `make serve` (`web/README.md`).

## Development

```
make test                       # tests in parallel, each on its own database cloned on the development server
make lint                       # rustfmt + clippy without warnings
make fmt                        # format the Rust sources
make web-check                  # the web client: Prettier, ESLint, type check, unit tests and build
make deny                       # RustSec advisories, licenses and sources of the crates (deny.toml)
make web-audit                  # known vulnerabilities of the web client's packages
make bench RECORDS=1000000      # ORM benchmark on a disposable database (ARGS="--modules mail --user admin --check bench/reference.json")
make cargo ARGS="tree -p crisol-orm"   # any other cargo command
make e2e-server                 # in one terminal: a throwaway database (E2E_DATABASE) served on 8091
make web-e2e                    # in another: the Playwright suite against it (web/README.md)
```

GitHub Actions (`.github/workflows/ci.yml`) runs the same targets on every push to `main` and every pull request: `make lint` and `make test` against PostgreSQL 17 with Paper Muncher printing PDFs, `make web-check`, the Playwright suite (`make e2e-server` and `make web-e2e`), `make deny`, `make web-audit` and the query budgets of `make bench` (`bench/reference.json`).

How to contribute, commit and propose a dependency is in [CONTRIBUTING.md](CONTRIBUTING.md); how to report a vulnerability, in [SECURITY.md](SECURITY.md). Code, identifiers and commit messages are in English.

## Documentation

| Document | Contents |
|---|---|
| [01 Architecture](docs/01-architecture.md) | Stack, crates and modules, request flow, jobs, PDF engine, repository structure |
| [02 Phase 0](docs/02-phase-0.md) | Historical: the core and the first benchmark |
| [03 API](docs/03-api.md) | JSON contract of API v1 (`GET /api/openapi.json` describes it too) |
| [04 Phase 1](docs/04-phase-1.md) | Historical: users, permissions, sessions, API and web client |
| [05 Roadmap](docs/05-roadmap-base-and-permissions.md) | Phases 2.0 to 2.8: the full base, permissions, jobs, messaging, sign-in security and reports |
| [06 ORM reference](docs/06-orm-reference.md) | Field kinds, model options, the environment and the extension points |
| [07 Translations](docs/07-translations.md) | `.pot` and `.po` files, languages and the exporter |
| [08 Permissions](docs/08-permissions.md) | Grants, scopes, restrictions, field access, explain and simulate |
| [09 Settings](docs/09-settings.md) | `res.config.settings`, parameters and defaults |
| [10 Jobs](docs/10-jobs.md) | The job queue, workers and scheduled actions |
| [11 Messaging](docs/11-messaging.md) | Chatter, followers, activities, outgoing mail and signup links |
| [12 Phone, SMS and sign-in](docs/12-phone-sms-and-sign-in.md) | Phone validation, SMS, two-factor authentication and RUC/DNI lookups |
| [13 Reports](docs/13-reports.md) | QWeb, report actions, layouts and the PDF engine |
| [14 Migrations](docs/14-migrations.md) | Versioned migrations of a module's data |
| [15 Writing a module](docs/15-writing-a-module.md) | A module from zero to installed, step by step |
| [16 Server actions](docs/16-server-actions.md) | Actions set up in the database and run from the Actions menu |
| [Benchmarks](docs/benchmarks.md) | Measurements, with method and hardware |
| [Web client](web/README.md) | The Angular client: layers, registries, URLs and conventions |

## Security notes for deployments

- Put HTTPS in front of `crisol serve`: session cookies are `Secure` and HSTS is sent unless `--insecure-cookie` is given, which is only for local development (`make serve` passes it and listens on loopback only).
- Name the reverse proxies with `--trusted-proxies` (loopback by default): only their `X-Forwarded-For`, `-Host` and `-Proto` are believed. Set `web.base.url.freeze` once `web.base.url` is right.
- Outgoing connections (SMS gateways, RUC/DNI lookups, SMTP) only reach public addresses; `--allow-private-egress` lets them reach a private network.
- PDF reports are printed by Paper Muncher (`docs/13-reports.md`), one sandboxed process per document without file or network access; install the release Crisol is tested with and keep it updated.
- Logins, reset links and second factor codes are rate limited, password changes end the other sessions, and secret fields are write-only and never tracked in the chatter (`docs/03-api.md`, `docs/06-orm-reference.md`).

## License

Crisol ERP is free software under the [Mozilla Public License 2.0](LICENSE) (`MPL-2.0`, as `Cargo.toml` and `web/package.json` declare): files you change stay under it, and it combines with code under other licenses. The data, fonts and libraries it ships keep their own licenses, listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
