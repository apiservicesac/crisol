# 02 · Phase 0: core (closed)

> **Historical record.** This is phase 0 as it closed on December 5, 2026, kept as written. The code has moved on since: there are more field kinds (`docs/06-orm-reference.md`), modules declare everything in `manifest.toml` and register their models in `impl Module` (`docs/15-writing-a-module.md`), method arguments are `serde_json::Value`, data files are XML (no CSV data), the release binary is no longer about 7 MB, and the numbers below are not today's (`docs/benchmarks.md`). For how Crisol works now, start with `docs/01-architecture.md`.

Closed on December 5, 2026. Everything runs with `make test`, `make lint` and `make bench`.

## What is built

| Piece | Crate | What it does |
|---|---|---|
| Macros | `crisol-macros` | `#[model]`, `#[extend]`, `#[methods]` with `#[api]` and `#[override_of]`; typed records with `read_as::<T>()` |
| Metadata | `crisol-core` | `Value`, `FieldValues`, 13 field types, `ModelDefinition`, `ModelExtension`, domains (`DomainParser`), `ModuleGraph` with deterministic order and `auto_install` modules |
| Registry and inheritance | `crisol-orm` | `RegistryBuilder` merges the fields of all modules in dependency order and builds method chains; `NextMethod` is `super()` |
| Execution | `crisol-orm` | `Environment` (one transaction), `RecordSet` with `read`, `write`, `unlink`, `call`; search with company rule |
| SQL | `crisol-orm` | Domain to SQL with the null semantics, `partner_id.city` paths, `any`; bulk INSERT and UPDATE with `unnest`; validated identifiers and values always as parameters |
| Computed fields | `crisol-orm` | Same record (with chained dependencies) and aggregates (`sum`, `count`, `min`, `max`) refreshed with one UPDATE per group |
| Schema | `crisol-orm` | `SchemaSynchronizer`: creates tables, columns, foreign keys, indexes and many2many tables; never deletes |
| XML | `crisol-views` | XPath (subset), view inheritance with `before`, `after`, `inside`, `replace`, `attributes`, `move`; resolution by priority; `<crisol>` data files; `invisible="..."` expressions compiled to JSON |
| Loader | `crisol-loader` | XML-only modules (`manifest.toml` + `<model inherit>` + views), `ir.model.data` with `module.name`, idempotent installation (creates the first time, updates afterwards), final view with all extensions applied |
| Permissions | `crisol-orm` | Company rule in search and also in read, write and delete by id (`AccessDenied`); internal recomputations skip it, like `sudo` |
| Indexes | `crisol-orm` | `trigram_index()` creates `pg_trgm` GIN indexes for `ilike`; `unique(&[...])` creates unique indexes |
| CLI | `crisol-cli` | `crisol module-install`, `crisol view base.view_partner_form`, `crisol db-sync`, `crisol inspect`, `crisol bench`, with `--addons-path` |
| Modules | `modules/base` | `res.company`, `res.partner`, `ir.module.module`, `ir.model.data`, `ir.ui.view`, contact views |

Tests: 99, including those of the ORM, the macros and the loader against a real PostgreSQL. Release binary of about 7 MB.

## Benchmark

These are phase 0's numbers, on a database with the schema only (no module data, user or `mail`); they are kept as history. Current numbers, with their method, date and hardware, are in [`benchmarks.md`](benchmarks.md).

With 100,000 contacts, `crisol bench --records 100000` created them in one call in 1,065 ms with 10 queries, ran an `ilike` search with its count in 100 ms (2 queries), read a page of 80 in 0.9 ms (1 query) and wrote one field on 10,000 contacts in 159 ms (1 query).

With 1,000,000 contacts, Crisol creates 83,000 records per second while maintaining the trigram index on the name (107,000 without it); the `ilike` search + count drops from 347 ms to 76 ms with that index; it creates 10,000 orders with 100,000 lines, subtotals and totals in 1.27 s with 13 queries, and recomputes 1,000 lines and their totals in 57 ms with 5 queries.

## How a module is written in Rust

```rust
#[model(name = "sale.order", description = "Sales order", order = "id desc")]
pub struct SaleOrder {
    pub id: i64,
    #[field(required)]
    pub partner_id: Many2one<Partner>,
    #[field(selection = [("draft", "Quotation"), ("sale", "Sales order")], default = "draft")]
    pub state: String,
    #[field(inverse = "order_id")]
    pub order_line: One2many<SaleOrderLine>,
    #[field(aggregate = "sum(order_line.price_subtotal)")]
    pub amount_untaxed: Decimal,
}

#[methods]
impl SaleOrder {
    /// Confirm the quotation
    #[api(write)]
    async fn action_confirm(environment: &mut Environment, records: RecordSet, arguments: Value) -> Result<Value, OrmError> {
        records.write(environment, FieldValues::new().with("state", "sale")).await?;
        Ok(Value::Null)
    }
}

// Another module (sale_stock):
#[extend(model = "sale.order")]
pub struct SaleOrderDelivery {
    pub warehouse_id: Many2one<Warehouse>,
}

#[methods]
impl SaleOrderDelivery {
    #[override_of("action_confirm")]
    async fn action_confirm(environment: &mut Environment, records: RecordSet, arguments: Value, next: NextMethod) -> Result<Value, OrmError> {
        let result = next.call(environment, records.clone(), arguments).await?; // super()
        // create deliveries...
        Ok(result)
    }
}
```

Calling `SaleOrder::action_confirm(...)` from Rust always walks the full override chain. `records.read_as::<SaleOrder>()` returns typed structs.

## Modules without compilation

A folder in the addons path with a manifest and XML data files. The loader test uses one as a fixture (`crates/crisol-loader/tests/fixtures/addons/partner_note`).

```
my_module/
├── manifest.toml          # name, version, depends = ["base"], data = [...]
└── data/my_module.xml
```

```xml
<model inherit="res.partner">
    <field name="x_note" type="char" string="Internal note"/>
</model>
<record id="view_partner_form_note" model="ir.ui.view">
    <field name="inherit_id" ref="base.view_partner_form"/>
    <field name="arch" type="xml">
        <field name="vat" position="after">
            <field name="x_note" invisible="not is_company"/>
        </field>
    </field>
</record>
```

```
crisol --addons-path /srv/crisol/addons module-install my_module
crisol --addons-path /srv/crisol/addons view base.view_partner_form --modules my_module
```

## Next: phase 1

Users, groups and model permissions (`access.csv`), sessions, the generic JSON API with OpenAPI, and the web client (Angular) that renders the resolved views.
