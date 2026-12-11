# Contributing to Crisol ERP

Thank you for helping. This page says how to set up, what a commit must pass, how commits are written, and how to propose a dependency. The working rules of the code (style, naming, errors, SQL) are in [CLAUDE.md](CLAUDE.md), the crate map and its dependency rules in [docs/01-architecture.md](docs/01-architecture.md), and how to write a module in [docs/15-writing-a-module.md](docs/15-writing-a-module.md).

Everything is written in English: code, comments, docs and commit messages. Spanish and other languages go to `.po` files (`docs/07-translations.md`).

Code carries almost no comments: names and code say what a type, function, field or line does, and an unclear name is renamed rather than explained. A comment stays only where a reader would otherwise make a mistake (a protocol or security constraint, a lock order, a block left empty on purpose), in one short line; each crate keeps a one-line `//!` summary. Comments are never data: the description of an API method is its `description = ".."`, the help of a command its clap doc comment.

## Set up

Follow the README's quick start: Git, GNU Make and Docker are all you need; every command runs in a container. `make test` needs the development PostgreSQL (`make db-up`), where each test clones its own database.

## Before each commit

Every commit leaves the repository green, so it can be reverted or bisected on its own. Run what your change touches:

| Changed | Run |
|---|---|
| Any Rust code, data file, view or `.po` | `make fmt`, then `make lint` and `make test` |
| An answer of the API, on purpose | `make snapshots` (rewrites `crates/crisol-server/tests/integration/snapshots/`), and read the diff: only the endpoints you meant to change |
| The web client (`web/`) | `make web-check` (Prettier, ESLint, type check, unit tests and build, zero warnings) |
| A screen the Playwright suite covers, or `web/e2e` | `make web-build`, `make e2e-server` in one terminal and `make web-e2e` in another |
| A component of the design catalog, on purpose | `make web-e2e ARGS="--update-snapshots=changed designCatalog"` (against `make e2e-server`; it rewrites only the screenshots that differ), and look at them before committing |
| Dependencies (`Cargo.toml`, `web/package.json`) | `make deny` and `make web-audit` |
| Set-based SQL of the ORM or `mail` | `make bench RECORDS=10000 ARGS="--modules mail --user admin --check bench/reference.json"` |
| A module's labels, views or messages | export its `.pot` again (`docs/07-translations.md`) |

The CI (`.github/workflows/ci.yml`) runs all of them on every pull request.

## Commits

- **Granular.** One logical change per commit: a fix, a feature step, a document. A refactor that a feature needs is its own commit before it. Do not mix formatting of unrelated code into a change.
- **Message.** An imperative subject in English of about 70 characters at most (`Add the archive operation to grants`, not `Added…` or `Fixes`), a blank line, then a body that says why: what was wrong or missing, and what the change does about it.
- **Author.** Commits are authored by the person who made them. Do not add `Co-Authored-By` lines or any AI or tool attribution to commits or pull requests.
- **No secrets.** Read the list of staged files before committing (`git status`, `git diff --cached --stat`). Never commit `.env` files, keys, passwords, production data or local databases; `git add -A` is how they slip in.
- **Docs with the code.** A change of behaviour updates the document that describes it (`docs/`, `web/README.md`) in the same pull request; a new command or option goes to the README or `docs/01-architecture.md`.

## Dependencies

No new dependency, Rust or JavaScript, goes in without the lead's approval. Propose it in an issue or in the pull request's description, with the vetting below, before writing code that relies on it:

1. **Need.** What it does that the standard library, a crate already in the tree (`cargo tree`) or a few lines of our own cannot do well.
2. **Age and use.** Years in use and downloads (crates.io, npm), and who depends on it.
3. **Maintainers.** The person or organization behind it, and whether it is maintained by more than one person.
4. **Activity.** A recent release and issues that get answers.
5. **Security.** Its RustSec or npm advisories, open and past, and how they were handled.
6. **License.** One `deny.toml` allows, compatible with MPL-2.0.
7. **Weight.** What it adds to the dependency tree and the binary; turn off default features that are not needed.

Use the latest maintained version, declare a Rust crate once in the root `Cargo.toml` (`[workspace.dependencies]`) and refer to it with `workspace = true`, and commit the updated `Cargo.lock` or `web/pnpm-lock.yaml`. `make deny` must pass; an advisory that does not apply is ignored in `deny.toml` only with its reason. Data, fonts or programs that are shipped are listed in `THIRD_PARTY_NOTICES.md`.

## Pull requests

Open them against `main`. Say what changes and why, how you verified it (the commands above, and the screens you looked at for UI changes), and anything left for later. Keep a pull request to one subject; several small ones are reviewed faster than one large one.

## Security issues

Do not open a public issue for a vulnerability: see [SECURITY.md](SECURITY.md).
