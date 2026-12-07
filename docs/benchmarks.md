# Benchmarks

Measured numbers, with how and where they were taken. They are a snapshot: rerun them before quoting them. The phase 0 table in `docs/02-phase-0.md` is history (a database with the schema only, before modules, users and `mail`).

## Method

- **Machine.** Intel i9-9900K (8 cores, 16 threads, 3.6 GHz), 62 GiB of RAM, Linux 6.8, Docker. The host also runs other services; it was mostly idle. The load generator runs on the same host.
- **Database.** A throwaway `postgres:17.12` container with the settings of `make db-up` (`shared_buffers=1GB`, `max_wal_size=4GB`) plus `pg_stat_statements` and `max_connections=300`.
- **Crisol.** Release binary built in `rust:1-slim-bookworm`. Databases made with `crisol module-install base` (base, web) and `crisol module-install mail` (base, web, mail, auth_signup, phone_validation, sms), no demo data.
- **ORM steps.** A harness linking the workspace crates runs each step on an installed database with an environment of the administrator and no policy (as `odoo shell`), the `mail` observers active; statements counted with `Environment::query_count`. Reads: median of three warm rounds.
- **HTTP.** `crisol serve --role web` (pool of 16) and a non-administrator internal user, on the `mail` database with 100,000 contacts and their 100,000 chatter notes. Each virtual user has its own session and keep-alive connection, warms up once and iterates for 30 s. Latency per iteration (the whole scenario), statements per iteration from `pg_stat_statements` with one user for 10 s.
  - List: `search_read` of 80 contacts with the 11 fields of the list view, plus `read_group` by country. With `count_limit` 10,000 as the web client sends it, and without (an exact count) for comparison.
  - Form: `read` of one contact with the 27 fields of the form, plus the chatter (`mail_thread_data`).
- **Odoo 19** (19.0-20261015, `contacts` installed, 2 to 8 workers) was measured the same way in the phase 2.9 audit; its numbers are quoted from there, not measured again.

`crisol bench` (`make bench`, a build with the `bench` feature of `crisol-cli`) runs the ORM steps on its own fresh database; `--modules mail --user admin` runs them on an installed one as a user, and `--check bench/reference.json` fails when a step runs more statements than its budget (CI does it with 10,000 contacts).

## December 7, 2026 (without the generic audit log)

`make bench RECORDS=100000 ARGS="--modules mail --user admin"`, before (main at 2903912, every change written to `audit.log`, one run) and after removing the audit log (two runs). Same machine; the host was busier than in block B, so times vary by up to a third between runs, while statements do not.

| Step | Before | Statements | After | Statements |
|---|---:|---:|---:|---:|
| Write a field on 10% | 638 ms | 9 | 439–561 ms | 6 |
| Write the email (tracked) on 1% | 123 ms | 22 | 105–149 ms | 20 |
| Create orders with lines and totals | 232 ms | 10 | 147–195 ms | 6 |
| Edit lines: subtotals and totals | 48 ms | 8 | 30–33 ms | 5 |
| Delete all orders | 15.6 ms | 4 | 12.4–12.8 ms | 2 |
| Create contacts (one call) | 14,793 ms | 56 | 14,342–14,378 ms | 54 |

The budgets of `bench/reference.json` for those steps are the counts measured with 10,000 contacts (write 6, create orders 6, edit lines 5, delete 2).

## December 7, 2026 (phase 2.9, block B)

Before: main at the audit (e2a9c15). After: the block B branch. Same machine, same method.

### ORM, 100,000 contacts

| Step | Odoo 19 | Crisol before | Crisol after | Statements Odoo → before → after |
|---|---:|---:|---:|---:|
| Create 100,000 contacts in one call, `base` (with commit) | 44,131 ms | 9,028 ms | 5,994 ms | 2,009 → 16 → 12 |
| Create 100,000 contacts in one call, `mail` (with commit) | 109,218 ms | 240,838 ms | 14,551 ms | 3,017 → ~1,317,000 → 54 (as a user, `crisol bench`) |
| Write a tracked field (`email`) on 1,000 contacts, `mail` | 1,478 ms | 2,597 ms | 105 ms | 2,018 → 16,991 → 19 |
| Write a tracked field on 1 contact, `mail` | 10.8 ms | 14.2 ms | 11.5 ms | 12 → 25 → 19 |
| Write `city` (not tracked) on 10,000 contacts | 756 ms | 344 ms | 384 ms | 211 → 1 → 1 |
| ilike search + count | 116 ms | 120 ms | 114 ms | 2 → 2 → 2 |
| `city = Lima` page of 80 + count | 31 ms | 48 ms | 41 ms | 2 → 2 → 2 |
| Read a page of 80 | 0.9 ms | 1.5 ms | 0.9 ms | 1 → 2 → 1 |
| `read_group` by city | 21 ms | 27 ms | 27 ms | 1 → 1 → 1 |

Writing `city` on many contacts got slower (344 → 384 ms here, 2.3 → 3.3 s on 90,000 of a million): the heap used to be half empty because every new row was written twice, so updates found room in the same page (HOT updates, no index touched). Now the table is compact, and an update moves the row and updates every index of it, trigram ones included, as in Odoo.

Creating contacts no longer rewrites every new row (their stored related and computed fields are prepared before the INSERT); what remains is the INSERT itself with its indexes (two trigram GIN indexes and the btrees), 3.3 s of the 5.5 s. With `mail`, the "created" notes, followers and tracking are posted in bulk.

### One million contacts (`base`)

| Measure | Odoo 19 | Crisol before | Crisol after |
|---|---:|---:|---:|
| Create 900,000 in one call | 399,421 ms in 9 calls (~2,250/s) | 74,072 ms (12,150/s) | 48,114 ms (18,700/s) |
| The list's ordered page (`EXPLAIN ANALYZE`) | 12 ms, index scan | 96 ms, seq scan + sort | 10 ms, index scan on `complete_name` |
| `city = Lima` (330,000) page + exact count | 55 ms | 172 ms | 65 ms |
| Count limited to 10,001 (the web client's) | — | — | 4.5 ms |
| ilike + count | 386 ms | 133 ms | 66–88 ms |
| `read_group` by city | 79 ms | 95 ms | 86–110 ms |
| Write `city` on 90,000 | 5,000 ms | 2,318 ms | 3,317 ms |
| `res_partner` heap / indexes / total | 197 / 247 / 444 MB | 332 / 340 / 672 MB | 185 / 208 / 393 MB |
| Database size | 466 MB | 686 MB | 407 MB |

### HTTP, one user

| Scenario | Odoo 19 (2 workers) p50 / p95 | Statements | Crisol before p50 / p95 | Statements | Crisol after p50 / p95 | Statements |
|---|---:|---:|---:|---:|---:|---:|
| List with exact count + `read_group` | 65.9 / 77.4 ms | 27.9 | 58.7 / 71.0 ms | 38.2 | 33.0 / 39.4 ms | 17.1 |
| List with `count_limit` + `read_group` | — | — | — | — | 22.9 / 29.4 ms | 17.1 |
| Form + chatter | 47.2 / 56.1 ms | 73.6 | 7.9 / 39.6 ms | 42.0 | 5.4 / 9.0 ms | 25.0 |

Statements per iteration count `BEGIN` and `COMMIT` of each request (`pg_stat_statements`; the bulk writes below count them as well). A request now pays one statement for its session, user, companies, groups and permission generation (six before) and one for its device.

### HTTP, concurrency (30 s per point)

| Server | Scenario | Users | it/s | p50 | p95 | p99 | Errors |
|---|---|---:|---:|---:|---:|---:|---:|
| Odoo, 8 workers | list | 100 | 70.0 | 991 ms | 2,969 ms | 3,712 ms | 0 |
| Crisol before | list (exact count) | 10 / 50 / 100 | 75.0 / 80.4 / 79.5 | 128 / 604 / 1,198 ms | 174 / 670 / 1,295 ms | 183 / 708 / 1,329 ms | 0 |
| Crisol after | list (exact count) | 10 / 50 / 100 | 159.5 / 201.5 / 202.4 | 63 / 244 / 482 ms | 73 / 269 / 518 ms | 76 / 280 / 530 ms | 0 |
| Crisol after | list (`count_limit`) | 10 / 50 / 100 | 229.8 / 282.5 / 285.3 | 44 / 175 / 344 ms | 51 / 195 / 376 ms | 53 / 205 / 388 ms | 0 |
| Odoo, 8 workers | form | 100 | 114.8 | 592 ms | 1,812 ms | 2,836 ms | 1 |
| Crisol before | form | 10 / 50 / 100 | 936 / 1,045 / 1,043 | 10.4 / 46.4 / 93.1 ms | 12.3 / 57.3 / 108.9 ms | 15.6 / 63.2 / 119.6 ms | 0 |
| Crisol after | form | 10 / 50 / 100 | 1,241 / 1,389 / 1,407 | 7.8 / 35.1 / 69.1 ms | 9.7 / 43.1 / 81.7 ms | 11.5 / 47.4 / 91.5 ms | 0 |

The list is bound by PostgreSQL (about 14 of the 16 threads); Crisol's process stays under one core and 175 MiB. The pool keeps 16 connections; `--db-pool-size` changes it.

### Bulk writes over HTTP (`POST /write`, administrator, `mail`)

| Write `email` and `phone` (tracked, audited) | Odoo 19 | Statements | Crisol before | Statements | Crisol after | Statements |
|---|---:|---:|---:|---:|---:|---:|
| 1 contact | 43.6 ms | 34 | 22.7 ms | 25 | 11.1 ms | 31 |
| 100 contacts | 279 ms | 240 | 272 ms | 1,925 | 37.3 ms | 31 |
| 1,000 contacts | 1,949 ms | 2,026 | 2,441 ms | 19,025 | 253 ms | 31 |

Statements counted with `pg_stat_statements`, `BEGIN` and `COMMIT` included; the request's session, device, permissions and audit are part of them, so they stay the same whatever the number of records. Archiving 1,000 contacts (`active` is not tracked) takes 16 statements and 60–65 ms (22 and 50 ms before).

### `crisol bench`

`make bench RECORDS=100000 ARGS="--modules mail --user admin"` (as the administrator, with permissions and `mail`):

| Step | Rows | Time | Statements |
|---|---:|---:|---:|
| Create contacts (one call) | 100,000 | 14,102 ms | 54 |
| ilike search + count | 34 | 128 ms | 2 |
| Ordered page + count limited to 10,001 | 80 | 31 ms | 2 |
| Read a page | 80 | 0.9 ms | 1 |
| Group by city | 3 | 25 ms | 1 |
| Write a field on 10% | 10,000 | 404 ms | 6 |
| Write the email (tracked) on 1% | 1,000 | 104 ms | 20 |
| Create orders with lines and totals | 10,000 lines | 135 ms | 6 |
| Edit lines: subtotals and totals | 1,000 | 29 ms | 5 |

`make bench RECORDS=1000000` (`base`, superuser) creates the million contacts in 52.2 s (19,200 per second, 102 statements; 12,000 per second before), with the trigram indexes on `name` and `complete_name` and the btree of `complete_name`. Phase 0's 83,000 per second were measured with the schema only and fewer indexed and stored fields; they no longer describe the installed system.

## December 7, 2026 (PDF reports with Paper Muncher)

Paper Muncher 0.10.0 (the toolchain image's package) driven by `PaperMuncherPdfEngine` from a release build, as the server runs it: one sandboxed process per document, body, header and footer served over its pipe. Warm medians of 30 prints, a batch timed twice. The samples are those of the phase 2.8 proposal (`capturas-rediseno/crisol-reportes`): a 3-page invoice of 64 lines and 100 one-page invoices, both with Lato inside the HTML (`@font-face` with a data URI in the body, header and footer) and again without it; and the 60-line test invoice of `modules/web/tests` in the Light layout (4 pages, no embedded font). Memory is the maximum resident size of one process (GNU `time`).

| Document | Time | PDF | Memory |
|---|---:|---:|---:|
| Proposal's invoice, 3 pages, with Lato | 348 ms | 46 KB | 17.8 MB |
| Proposal's invoice, 3 pages, without the font | 32 ms | 35 KB | 16.8 MB |
| Light test invoice, 4 pages | 39 ms | 24 KB | 16.6 MB |

| 100 one-page invoices | One after another (as a report prints its records) | 16 at a time (one per processor) |
|---|---:|---:|
| With Lato | 34.4 s (344 ms each) | 5.9 s |
| Without the font | 2.5 s (25 ms each) | 0.41 s |

Fonts are what costs: a document that embeds Lato spends about 110 ms per part (body, header, footer) loading it, and served once over the pipe instead of inlined it still takes about 150 ms; read from a file, as in the proposal (30 ms), it costs almost nothing, but the sandbox forbids files. Without embedded fonts a page costs 8–25 ms, below the proposal's Chromium (about 200 ms for the invoice, 1.2 s for the batch in one browser), with 17 MB per process instead of a 300 MB browser. Paper Muncher's package installs 44 MB in `/opt/paper-muncher` (an 11.7 MB binary, its fonts and Unicode data) and adds 61 MB to the toolchain image with its libraries.
