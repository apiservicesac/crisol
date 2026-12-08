# 14 · Module migrations

A module's code and its data change between versions. Most changes need no migration: `crisol module-install` synchronizes the schema (new tables, new columns, a column that became translatable or optional), reloads the module's data files and deletes the records the module no longer ships. A migration is needed when old data must be rewritten for the new code: a column renamed, values moved to another field, a selection value replaced, records merged.

Migrations work like Odoo's `migrations/<version>/pre-*.py` and `post-*.py`, written in Rust through the module API.

## When a migration runs

`ir.module.module.latest_version` records the version of each installed module. When the modules are installed or updated, `MigrationRunner` reads those versions before anything changes, and for every installed module whose manifest has a newer `version`, it runs each migration with

```
installed version < migration version <= manifest version
```

in version order. Versions are numbers separated by dots (`1.1.0`, Odoo's `19.0.1.1`), compared number by number; `1.1` equals `1.1.0`.

| Step | When | What it may use |
|---|---|---|
| `pre` | before the schema of the new code is synchronized, for every module in dependency order | SQL through `environment.execute(..)`: the tables still have the old columns, the registry is already the new one |
| `post` | after the module's data files are loaded and its terms translated | the ORM: the new fields exist and the module's records are loaded |

The update records the manifest's version in `ir.module.module`, so a migration runs once. A fresh install runs no migration: the module's data already is at its version. Everything runs in the installation's transaction: a failing migration rolls the whole update back.

## Writing one

A migration is a type implementing `ModuleMigration` in the module's `src/migrations/` folder, named after what it does, listed by the module's `migrations()`:

```rust
use crisol_core::BoxFuture;
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{Environment, ModuleMigration, OrmError};

/// 1.1.0: `sale.order.note` became `internal_note`.
pub struct RenameOrderNote;

impl ModuleMigration for RenameOrderNote {
    fn version(&self) -> &str {
        "1.1.0"
    }

    fn pre<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let sql = format!(
                "ALTER TABLE {} RENAME COLUMN {} TO {}",
                SqlIdentifier::quote("sale_order")?,
                SqlIdentifier::quote("note")?,
                SqlIdentifier::quote("internal_note")?
            );
            environment.execute(SqlStatement::without_parameters(sql)).await?;
            Ok(())
        })
    }
}
```

```rust
#[module(manifest = "manifest.toml")]
impl Module for SaleModule {
    fn register(&self, registry: &mut RegistryBuilder) { /* … */ }

    fn migrations(&self) -> Vec<Arc<dyn ModuleMigration>> {
        vec![Arc::new(RenameOrderNote)]
    }
}
```

and the manifest's `version` moves to `1.1.0`. `pre` and `post` both default to doing nothing; write the one the change needs.

Rules:

- A `pre` step writes SQL only, with identifiers through `SqlIdentifier::quote` and values bound, as everywhere else. The ORM would read the new fields, which have no column yet.
- Nothing is dropped for you. The schema synchronizer never drops a table or a column; a migration that wants old data gone says so.
- External identifiers a module renamed are declared in `migrations/renamed_identifiers.csv` instead (`Module::renamed_identifiers`): their records keep their links.
- Test a migration the way `crates/crisol-loader/tests/integration/module_migration_test.rs` does: install version A of a module in a test database, write data the way A did, install version B and read the result.
