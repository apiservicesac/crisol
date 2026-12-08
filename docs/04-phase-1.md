# 04 · Phase 1: complete base, API and web client

> **Historical record.** Phase 1 as it was built, kept as written. Since then permissions became `crisol.grant` records (`docs/08-permissions.md`; Odoo's `ir.model.access.csv` is imported, not shipped), the base grew through phase 2 (`docs/05-roadmap-base-and-permissions.md`), and the "Try it" steps below are replaced by the README's quick start, which creates the database and passes the password into the container.

## What is built

| Piece | Where | What it does |
|---|---|---|
| `base` models | `modules/base` | `res.users`, `res.groups` (with `implied_ids`), `ir.model.access`, `ir.ui.menu`, `ir.actions.act_window`, `auth.session`, `res.currency`, `res.country`, `ir.sequence`, in addition to companies, contacts, views, modules and external identifiers |
| Data | `modules/base/data`, `security/ir.model.access.csv` | Main company, currencies (PEN, USD, EUR), countries, groups *Internal user* and *Administrator*, `admin` user, permissions per group, views, menus and actions |
| Security | `crates/crisol-security` | Argon2id passwords, random session tokens with only their SHA-256 stored in the database, groups with inheritance (`implied_ids`) in a recursive query, model permissions per group |
| API | `crates/crisol-server` | The contract in [03 API](03-api.md): session with HttpOnly cookie, menus filtered by group and permission, translated metadata, resolved or generated views, CRUD, `name_search`, calls to `#[api]` methods, OpenAPI |
| Translations | `crisol-loader` | `.po` per module (compiled and XML-only), `crisol i18n-export <module>` generates the `.pot`, the user's language translates labels, options, menus and view texts (since phase 2, Odoo-format files stored as translated records: `docs/07-translations.md`) |
| ORM | `crisol-orm` | Searches hide archived records (`active = false`) unless the domain mentions `active`, like Odoo's `active_test` |
| XML data | `crisol-views`, `crisol-loader` | Odoo-style CSV files (`model.csv`, `field:id` columns) and `refs="a,b"` for many2many |
| Web client | `web/` | Angular + TypeScript + Tailwind + Transloco: login, menu, list, kanban, form with widgets by type, `invisible`/`readonly`/`required` expressions, search, pagination |

## Try it

```
make db-up
make cargo ARGS="run -p crisol-cli -- --database-url postgres://crisol:crisol@127.0.0.1:55432/crisol_demo module-install base"
CRISOL_PASSWORD='a-long-password' make cargo ARGS="run -p crisol-cli -- --database-url postgres://crisol:crisol@127.0.0.1:55432/crisol_demo user-password admin"
make web-install && make web-build
make serve ARGS="--database-url ..."   # or: crisol serve --listen 127.0.0.1:8090 --web-dir web/dist
```

Open http://127.0.0.1:8090 and log in with `admin`.

## Decisions

- Model permissions are checked at the API boundary. Inside the server, module code works as `sudo`, except for the company rule, which the ORM always applies in searches, reads and writes.
- The password hash and the session token are `sensitive` fields: they are not returned by the API and cannot be written through it.
- There is no generic audit log, as in Odoo: changes of models that inherit `mail.thread` are tracked in their chatter (`docs/11-messaging.md`).
