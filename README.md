# Crisol ERP

Open source ERP written in Rust. It is modular and inheritable like Odoo, but it accesses the database in a predictable way, installs as a single binary plus PostgreSQL, and hides no magic.

## Principles

1. **Familiar to Odoo users.** Named models (`sale.order`), model inheritance, methods and views, `manifest`, `access.csv`, XML views, CSV data and `.po` translations.
2. **Performance by design.** All data access is translated to set-based SQL, with no implicit recompute cascades and no arbitrary access rules converted to SQL.
3. **Lightweight.** One static binary (`crisol`) and PostgreSQL, with Odoo's Paper Muncher installed beside it for PDF reports. No wkhtmltopdf, no browser, no Redis and no message broker in version 1.
4. **Explicit control.** Every extension goes through a declared point, and the inheritance order is set by the dependency graph, never by import order or the linker.
5. **Simple.** If an Odoo feature exists for historical reasons and almost nobody uses it, it is not copied.

## Design documents

| Document | Contents |
|---|---|
| [01 Architecture](docs/01-architecture.md) | Stack, processes, request flow, repository structure, deployment |
| [02 Phase 0](docs/02-phase-0.md) | Core, benchmark against Odoo 19 |
| [03 API](docs/03-api.md) | JSON contract of API v1 |
| [04 Phase 1](docs/04-phase-1.md) | Users, permissions, sessions, API, translations and web client |
| [Benchmarks](docs/benchmarks.md) | Current measurements against Odoo 19, method and hardware |

## Development

Everything runs in Docker through the Makefile:

```
make db-up                      # development PostgreSQL on 127.0.0.1:55432
make test                       # tests in parallel, each on its own database cloned on the development server
make lint                       # rustfmt + clippy without warnings
make deny                       # RustSec advisories, licenses and sources of the crates (deny.toml)
make web-audit                  # known vulnerabilities of the web client's packages
make bench RECORDS=1000000      # ORM benchmark on a disposable database (ARGS="--modules mail --user admin --check bench/reference.json")
make cargo ARGS="run -p crisol-cli -- inspect res.partner"
make web-install && make web-build   # web client in web/dist
make e2e-server & make web-e2e       # Playwright smoke suite against a throwaway database and server
make serve                           # API + client at http://127.0.0.1:8090, with the job workers (--role all)
```

GitHub Actions (`.github/workflows/ci.yml`) runs the same targets on every push to `main` and every pull request: `make lint` and `make test` against PostgreSQL 17 with Paper Muncher printing PDFs, `make web-check`, the Playwright smoke suite (`make e2e-server` and `make web-e2e`), `make deny`, `make web-audit` and the query budgets of `make bench` (`bench/reference.json`).

Code, identifiers and commit messages are in English.

## Security notes for deployments

- Put HTTPS in front of `crisol serve`: session cookies are `Secure` and HSTS is sent unless `--insecure-cookie` is given, which is only for local development (`make serve` passes it).
- Name the reverse proxies with `--trusted-proxies` (loopback by default): only their `X-Forwarded-For`, `-Host` and `-Proto` are believed. Set `web.base.url.freeze` once `web.base.url` is right.
- Outgoing connections (SMS gateways, RUC/DNI lookups, SMTP) only reach public addresses; `--allow-private-egress` lets them reach a private network.
- PDF reports are printed by Paper Muncher (`docs/13-reports.md`), one sandboxed process per document without file or network access; install the release Crisol is tested with and keep it updated.
- Logins, reset links and second factor codes are rate limited, password changes end the other sessions, and secret fields are write-only and never tracked in the chatter (`docs/03-api.md`, `docs/06-orm-reference.md`).

## License

Crisol ERP is free software under the [Mozilla Public License 2.0](LICENSE) (`MPL-2.0`, as `Cargo.toml` and `web/package.json` declare): files you change stay under it, and it combines with code under other licenses. The data, fonts and libraries it ships keep their own licenses, listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
