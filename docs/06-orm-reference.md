# 06 · ORM reference

Every field kind and model option of the Crisol ORM, with the builder API (`crisol-core`) and the macro syntax (`crisol-macros`). The rules behind all of them: SQL is set-based (one statement per batch, never one per record), every dependency is declared, and nothing cascades implicitly.

## Field kinds

| Kind | Builder | Rust type in `#[model]` | Column | Domain operators |
|---|---|---|---|---|
| char | `FieldDefinition::char("name")` | `String` | `character varying` | all comparisons, `in`, `like`/`ilike` |
| text | `FieldDefinition::text("note")` | `String` + `#[field(text)]` | `text` | as char |
| html | `FieldDefinition::html("body")` | `Html` | `text` | as char |
| boolean | `FieldDefinition::boolean("active")` | `bool` | `boolean` | `=`, `!=` |
| integer | `FieldDefinition::integer("sequence")` | `i64` | `bigint` | comparisons, `in` |
| float | `FieldDefinition::float("weight")` | `f64` | `double precision` | comparisons, `in` |
| monetary | `FieldDefinition::monetary("amount")` | `Decimal` | `numeric` | comparisons, `in` |
| date | `FieldDefinition::date("date_order")` | `NaiveDate` | `date` | comparisons, `in` |
| datetime | `FieldDefinition::datetime("checked_at")` | `DateTime<Utc>` | `timestamp with time zone` | comparisons, `in` |
| selection | `FieldDefinition::selection("state", &[("draft", "Draft")])` | `String` + `#[field(selection = [..])]` | `character varying` | as char |
| selection from an enum | `FieldDefinition::selection("state", TicketState::OPTIONS)` | The enum + `#[field(selection)]` | `character varying` | as char |
| selection from a method | `FieldDefinition::selection_from("lang", "lang_get")` | `String` + `#[field(selection = "lang_get")]` | `character varying` | as char |
| json | `FieldDefinition::json("data")` | `serde_json::Value` | `jsonb` | `=`, `!=` |
| properties | `FieldDefinition::properties("lead_properties")` | `Properties` | `jsonb` (object) | `= false`, `!= false` |
| binary | `FieldDefinition::binary("file")` | `Binary` | none (`ir.attachment` row) | `= false`, `!= false` |
| image | `FieldDefinition::image("logo").max_size(1920, 1920)` | `Image` + `#[field(max_width = .., max_height = ..)]` | as binary | `= false`, `!= false` |
| many2one | `FieldDefinition::many2one("partner_id", "res.partner")` | `Many2one<Partner>` | `bigint` + foreign key + index | comparisons, `in`, paths (`partner_id.city`), `any`, `child_of`, `parent_of` |
| one2many | `FieldDefinition::one2many("line_ids", "sale.order.line", "order_id")` | `One2many<Line>` + `#[field(inverse = "..")]` | none | `in`, `= false`, `any` |
| many2many | `FieldDefinition::many2many("tag_ids", "res.partner.category", "rel", "partner_id", "category_id")` | `Many2many<Tag>` | relation table | `in`, `= false`, `any`, `child_of` |

An integer field with `.model_field("res_model")` (macro `model_field = "res_model"`) is the `Many2oneReference`: the id of a record of the model its char field names (`ir.attachment.res_id`, `mail.message.res_id`); the permission engine's `related` scope follows it (`docs/08-permissions.md`).

Wrap any type in `Option<..>` when the field may be empty. Common options: `.string("Label")`, `.help("..")`, `.required()`, `.readonly()`, `.index(true)`, `.trigram_index()`, `.sensitive()`, `.secret()`, `.on_delete(OnDelete::Cascade)` (macro: `string`, `help`, `required`, `readonly`, `index`, `index = "trigram"`, `sensitive`, `secret`, `on_delete = "cascade"`). A `sensitive` field (password hashes, token digests) is hidden from every user and only code in `as_superuser` reads or writes it; a `secret` field (a credential the server needs in clear, such as `ir.mail_server.smtp_pass`) is written like any field but never logged nor sent back to clients: neither is tracked in the chatter, and a `secret` settings field bound to a parameter is not read back into the settings form (left blank, it keeps its value).

### html

Written values are sanitized with an allow-list (`HtmlSanitizer`, built on `ammonia`): headings, paragraphs, inline formatting, lists, tables, links and images are kept; scripts, styles, event handlers, forms, frames, SVG, MathML and comments are removed; links get `rel="noopener noreferrer"`; only `http`, `https`, `mailto` and `tel` URLs survive; inline `style` keeps a few safe properties (`color`, `background-color`, `font-size`, `font-style`, `font-weight`, `text-align`, `text-decoration`, `vertical-align`).

```rust
#[field(translate)]
pub description: Option<Html>,
```

### binary and image

The content never enters the database and the field has no column. As, each record and field with a content has an `ir.attachment` row (`res_model`, `res_field`, `res_id`) holding its `checksum` (SHA-256, 64 hex digits, the content address), `file_size` and `mimetype`; the bytes go to the `AttachmentStore` set on the environment. `DiskAttachmentStore` stores files under `<directory>/<first two digits>/<hash>`, written to a temporary name and renamed; equal contents are stored once. `ir.attachment` is declared by `base`: a registry with binary fields and without it (or without one of the columns of `FieldAttachments::REQUIRED_FIELDS`) fails to build.

```rust
let environment = environment.with_attachment_store(Arc::new(DiskAttachmentStore::new("/srv/crisol/filestore")));
records.write(&mut environment, FieldValues::new().with("logo", png_bytes)).await?;   // Value::Bytes
let reference = /* read "logo" */;                                                     // Value::Text(checksum)
let bytes = environment.attachment_store().unwrap().load(&reference).await?;
```

- Writes take `Value::Bytes` (API: a base64 string) or the reference of a content already in the store (API: the checksum returned by `POST /api/v1/content`); a reference that is not in the store is refused. `Value::Null` (`false`) deletes the row.
- Reads return the reference, all binary fields of a read in one query; typed records read it as `Binary` / `Image` (`.reference()`).
- `= false` / `!= false` compile to `NOT EXISTS` / `EXISTS` on `ir_attachment`; binary fields cannot be ordered or grouped by.
- Deleting records deletes every attachment of theirs, of a field or not.
- The MIME type is detected from the bytes (`MimeSniffer`: signatures, RIFF/ISO and ZIP containers, text formats), never taken from the client; the file name only refines Office 97 containers and plain text, and never yields a type a browser would run.

Images are checked and scaled when written (`ImageProcessor`, the `image_process`): only PNG, JPEG, GIF and WebP recognized from the content are accepted (SVG is refused), images above 50 megapixels are refused before decoding and decoding allocates at most 200 MB (8 bits per channel at that size), the work runs on the blocking pool one image per core at a time, the EXIF orientation is applied, and images larger than `max_width` × `max_height` (0: no bound) are scaled down keeping their aspect ratio, never up, in their own format. `max_bytes` (10 MiB by default) bounds the uploaded size.

Resized copies are the stored related images: an `Image` field related to another image field of the same record is regenerated from it at each write, from the same decoded image, and cannot be written itself. A copy of an image that already fits shares its file.

```rust
#[field(max_width = 1920, max_height = 1920)]
pub image_1920: Option<Image>,
#[field(related = "image_1920", store, max_width = 128, max_height = 128)]
pub image_128: Option<Image>,

FieldDefinition::image("image_128").max_size(128, 128).resized_from("image_1920")
```

`AttachmentGarbageCollector::collect(environment, store, grace)` (command `crisol attachment-gc [--grace-minutes 60]`) deletes the stored contents no `ir.attachment` row references, keeping the ones written during the grace period, which a transaction in flight may be about to reference. Base's daily auto-vacuum runs it too (`docs/10-jobs.md`).

### properties

A JSON object (`jsonb`); anything else is a validation error. Reads as `Properties` (`.get("key")`), empty when unset.

## Field options

### Translatable fields

```rust
FieldDefinition::char("name").translate()           // #[field(translate)] pub name: String
```

Char, text and html fields only. The column is `jsonb` keyed by language code: `{"en_US": "Peru", "es_PE": "Perú"}`; module translations are stored under the full code of each active language (`docs/07-translations.md`).

- The environment's context carries the language: `environment.with_context(|context| context.with_language("es_PE"))` (`en_US` by default; the server uses the user's language), read with `environment.context().language()`. `environment.context_mut().set_language(..)` switches it inside a transaction.
- Reads return the text for the language, falling back to its base language, then `en_US`, then any stored value: `es_PE` → `es` → `en_US` → first.
- Writes set the current language only; creating (or writing a field that was empty) also fills `en_US`. Writing `false` clears every language.
- `=`, `ilike` and the other operators, `order` and `read_group` use `COALESCE(name->>'es_PE', name->>'es', name->>'en_US')`.
- Translatable fields get no index (the expression differs per language) and cannot be computed.
- Making an existing field translatable turns its column into `jsonb` at schema sync, the old text becoming the `en_US` value.

Fields holding XML (view architectures) are translated term by term: `FieldDefinition::text("arch_db").translate_terms()` (macro: `#[field(translate = "terms", text)]`). Every language keeps the same structure with its own texts and labels; writing the source (`en_US`) value drops the other languages, which the translation import rebuilds from the new terms (see `docs/07-translations.md`).

### Decimals and currencies

Float and monetary fields declare their decimals: fixed, `FieldDefinition::float("ratio").digits(16, 4)` (`#[field(digits = (16, 4))]`), or a named `decimal.precision`, `FieldDefinition::float("price_unit").decimal_precision("Product Price")` (`#[field(digits = "Product Price")]`), whose decimals `base` reads from its records (2 for a name without one, as `precision_get`). The module that uses a precision ships its `decimal.precision` record.

A monetary field without digits is an amount: its currency is the many2one its `currency_field` names (`#[field(currency_field = "company_currency_id")]`), `currency_id` when the model has one. A monetary field with digits is an exact decimal without currency (a rate). `GET /fields` gives both resolved (`"digits": [16, 4]`, `"currency_field": "currency_id"`), so views need no `digits` or `options` to show them; an arch's own still wins.

Data files load translations with a `lang` attribute; the other values of the record load first, then each language is written with the environment switched to it:

```xml
<record id="pe" model="res.country">
    <field name="name">Peru</field>
    <field name="name" lang="es">Perú</field>
    <field name="code">PE</field>
</record>
```

### Related fields

```rust
FieldDefinition::selection("partner_lang", &[]).related("partner_id.lang")        // not stored
FieldDefinition::char("country_code").related("partner_id.country_id.code").store() // stored

#[field(related = "partner_id.lang")] pub partner_lang: Option<String>,
#[field(related = "partner_id.country_id.code", store)] pub country_code: Option<String>,
```

Every hop but the last must be a many2one. The declared kind must match the target's (the registry then copies the exact target kind, so selection options and comodels come from the source, and the `translate` flag too). Hops through other non-stored related or delegated fields are expanded by the registry.

- **Not stored**: no column. Reading costs one query per hop, shared by every related field that follows the same many2one, for the whole record set. Domains compile through the path (`partner_id IN (SELECT id FROM res_partner WHERE ...)`); ordering adds one `LEFT JOIN` per hop. Cannot be grouped by.
- **Stored**: a column kept up to date with one `UPDATE ... FROM (joins)` per trigger: when the link of the record changes (and at create), and when any field along the path changes on the linked records. Only rows whose value changes are written, and their dependents (computed fields, aggregates, other stored related fields) are propagated. After a create, the same-record computed fields depending on a stored related field, or on `id`, are computed once the rows exist and their related values are filled: one read and one UPDATE.
- **Writable** when the path is a single many2one hop: the value is written on the linked records (one query for the links, one write). Longer paths are read-only.

Limitation: when a record along the path is deleted and the database sets the link to null, stored related values are not refreshed.

### Computed fields

```rust
FieldDefinition::char("label").computed(&["name", "kind"], Arc::new(ContactLabel))          // computed on read
FieldDefinition::char("complete_name").computed(&["name", "parent_name"], Arc::new(CompleteName)).store()

#[field(compute = ContactLabel, depends = ["name", "kind"])] pub label: Option<String>,
#[field(compute = CompleteName, store, depends = ["name", "parent_name"])] pub complete_name: Option<String>,
```

A `FieldComputer` gets the record's values for every declared dependency and returns the field's value; a method of the model may compute it instead when it needs other records (below). As, a computed field is **not stored** unless declared `store`:

- **Not stored**: no column; it is computed each time it is read. The dependencies not asked for are read in the same pass (computed ones included, in dependency order) and dropped from the result. It cannot be ordered or grouped by, nor copied by a stored related field, and it can be searched only through a search method (below).
- **Stored**: a column recomputed in the same create or write when a dependency changes (one read of the dependencies, one `UPDATE ... FROM unnest(...)`). After a create, those depending on `id` or on a stored related field are computed once the rows exist.

Dependencies are fields of the same record or paths through many2one fields, `"parent_id.lang"` (`DependencyPath`): a path is read like a non-stored related field (at create, one read per path for all the rows) and triggers recomputation only when its first many2one changes.

Computed fields are read-only unless:

| Declared | Builder | Writing the field |
|---|---|---|
| `inverse = Type` (`FieldInverse`) | `.inverse(Arc::new(Type))` | its value is checked (a selection's options), the inverse turns it into values of the fields it comes from, which join the write; a stored field keeps the written value too |
| `store, readonly = false` | `.store().writable()` | The value is stored as is; a value given at create replaces the computed one, a written value stays until a dependency changes and the field is recomputed |

```rust
impl FieldComputer for CompanyType {    // company_type from is_company
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> { .. }
}
impl FieldInverse for CompanyType {     // is_company from company_type
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let is_company = values.get("company_type").and_then(Value::as_text) == Some("company");
        Ok(FieldValues::new().with("is_company", is_company))
    }
}

#[field(selection = [("person", "Person"), ("company", "Company")],
        compute = CompanyType, inverse = CompanyType, depends = ["is_company"])]
pub company_type: Option<String>,
```

The inverse receives the values being written (a create's whole row) and runs before the write; when a write lacks a stored field the inverse depends on, each record is written with its own current value of it, so the inverse sees its record (writing `perm_read` on several grants keeps each grant's other operations), so delegated copies of the field (`res.users.company_type`) are written through their parent. A field written in the same write as its dependencies keeps the written value protects it.

`search = Type` (`FieldSearch`, builder `.search(..)`) makes a non-stored computed field searchable: each condition on it becomes the domain the search method gives, compiled in its place.

`Environment::onchange(model, values, Some(changed_field))` (API: `POST /models/{model}/onchange`) gives what changing a field of a form changes, without writing: the inverse of the changed field, then the onchange methods watching the fields changed so far, then every computed field whose dependencies changed, in dependency order, paths read on the linked records. With `None`, the values are a new record's: the defaults of the fields they lack (as a create would apply them), then every computed field they lack.

### Onchange methods

```rust
ModelExtension::new("res.partner").onchange(&["phone", "country_id"], "onchange_phone_validation")
ModelDefinition::new("x.note", "Note").onchange(&["name"], "onchange_name")
```

the `@api.onchange('phone', 'country_id')`: when a form changes one of the fields, the model method is called (once per onchange, on the record being edited, none for a new one) with `{"values": {..}}`, the form's values in the API's JSON form, and answers an object with the values of other fields, which join the form; they may run other onchange methods and recompute the computed fields depending on them. Nothing is written: saving writes what the form holds. The method is an ordinary model method (`#[api(private)]`, overridable); the registry refuses an onchange naming a field or a method the model lacks. `GET /fields` marks the fields an onchange watches with `"onchange": true`, so the web client asks the server when they change.

### Compute and inverse methods

A `FieldComputer` only sees its record's values. When a computation needs other records (counting the active languages, looking for another contact with the same tax ID, converting a rate with the company currency's rate), it is a method of the model:

```rust
FieldDefinition::integer("active_lang_count").computed_by_method(&["lang"], "compute_active_lang_count")
FieldDefinition::monetary("company_rate")
    .computed_by_method(&["rate", "currency_id", "company_id"], "compute_company_rate")
    .inverse_method("inverse_company_rate")

#[field(compute = "compute_active_lang_count", depends = ["lang"])] pub active_lang_count: i64,
#[field(compute = "compute_company_rate", inverse = "inverse_company_rate", depends = [..])] pub company_rate: Decimal,

#[api(private)]
async fn compute_active_lang_count(environment: &mut Environment, records: RecordSet, arguments: Value) -> Result<Value, OrmError> { .. }
```

- The compute method is called once per batch (a read, a recomputation, a create, an onchange) with `{"records": [{..}, ..]}`: each record's dependency values in the API's JSON form, with `id` (`false` for a record not created yet, such as a form being edited); the record set holds the ids that exist. It answers one value per record, in order.
- The inverse method is called with `{"values": {..}}`, the values being written (the field's new value among them, and the current values of the stored fields it depends on), on the written records (none at create), and answers an object with the values of other fields to write.
- Both run in the caller's environment (user, company, language, transaction), so they read and search other records with the user's rights, or call `as_superuser` for what the user may not see. They are ordinary methods: another module can override them (`#[override_of]`), and the registry refuses a field naming a method its model lacks.
- Dependencies keep their meaning: `depends` gives the values the method receives, which changes recompute a stored field, and which changes of a form ask the onchange again. Records found through the environment are not dependencies: a field **without store** is computed at each read and always sees them as they are (what the `depends_context` and cache invalidation achieve); a **stored** field is only recomputed when its declared dependencies change. Use stored method computes for values that only need to be right when the record changes.
- A non-stored computed many2one has no column and no foreign key; it is read as the id the method answers.

### Selections from an enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Selection)]
pub enum TicketState {
    Draft,                                                    // "draft", "Draft"
    InProgress,                                               // "in_progress", "In Progress"
    #[selection(code = "to close", label = "To be closed")]
    ToClose,
}

#[field(selection, default = TicketState::Draft, required)]
pub state: TicketState,
```

`#[derive(Selection)]` (`crisol_macros`) writes the options once, for the field and for the code that compares them: `code()`, `parse(..)`, the conversion to and from `Value`, and JSON. Use it when the code of the module names the options. A selection that other modules extend with options of their own stays a `String` with `selection = [..]`, since the enum could not read theirs.

### Selections from a method

```rust
#[field(string = "Language", selection = "lang_get")]
pub lang: Option<String>,

#[api(private)]
async fn lang_get(environment: &mut Environment, records: RecordSet, arguments: Value) -> Result<Value, OrmError> {
    // [["en_US", "English (US)"], ["es_PE", "Spanish (PE) / Español (PE)"]]
}
```

The options of the field come from a method of the model that declares it, which answers `[[value, label], ...]` with labels in the user's language. `SelectionResolver` asks it once per field (related and delegated fields ask their source's), creates and writes check values against it, and `GET /fields` lists the options it answers. Such options are not reflected into `ir.model.fields.selection` nor exported to `.pot` files.

### Defaults

```rust
FieldDefinition::char("state").default("draft")            // #[field(default = "draft")]
FieldDefinition::many2one("user_id", "res.users").default_user()       // #[field(default = user())]
FieldDefinition::many2one("company_id", "res.company").default_company() // #[field(default = company())]
FieldDefinition::date("date_order").default_today()       // #[field(default = today())]
FieldDefinition::datetime("assigned_at").default_now()    // #[field(default = now())]
FieldDefinition::char("lang").default_language()          // #[field(default = lang())]
FieldDefinition::char("tz").default_timezone()            // #[field(default = tz())]
```

Resolved once per create call from the environment's context (`EnvironmentContext`): `with_user`, `with_company` (or the first of `with_companies`), and `with_timezone("America/Lima")` for `today` (the date in the user's timezone, computed by PostgreSQL; UTC without a timezone). `now` is the same instant for every row of the call. `lang` and `tz` take the environment's language (`with_language`, `en_US` by default) and timezone (empty without one), the `self.env.lang` and the context's `tz`.

Stored defaults plug in through `DefaultsProvider`, registered with `RegistryBuilder::defaults_provider`. Providers run once per create call and model and may give stored fields and many2many id lists; precedence is: values passed by the caller, then providers (later modules win), then dynamic defaults, then constant defaults. Base registers `ir.default` itself (`DefaultValues`) and the groups of new users (`NewUserGroups`), see `docs/09-settings.md`.

### Copying records

```rust
let copies = records.copy(&mut environment, &FieldValues::new().with("code", "COPY")).await?;
#[field(copy = false)]   // FieldDefinition::copy(false): left out of copies
pub reference: Option<String>,
#[field(inverse = "order_id", copy = true)]   // the lines are copied with the order
pub order_line: One2many<SaleOrderLine>,
```

`RecordSet::copy` creates one record per original, in order, with the values of its copied fields and then the given defaults, through the public `create` (the user's rights to read the originals and create the copies apply, and observers are told). A field is copied unless it says `copy = false`, except one2many, computed, related and resized fields, which are left out unless they say `copy = true`. Many2many fields keep the same links; a one2many field that is copied copies its children with their inverse pointing at the new record. Binary contents are shared, not duplicated. Through a delegation (`_inherits`) the parent's copied fields are copied too, so the copy gets a parent of its own. Translations other than the environment's language are not copied.

## Model options

### Delegation inheritance (`_inherits`)

```rust
ModelDefinition::new("res.users", "User").inherits("res.partner", "partner_id")
#[model(name = "res.users", inherits = (Partner::NAME, "partner_id"))]
```

- `model`, `inherit` and the parent of `inherits` take the model's `NAME` constant, as `config_parameter` takes the constant of its key; a string literal (`inherits = "res.partner:partner_id"`) is for a model whose crate is not a dependency.
- The child gets a required many2one `partner_id` (cascade, indexed), declared or not.
- Every parent field (including fields other modules add to the parent, such as `l10n_pe_*` localization fields, and the parent's own delegated fields) appears on the child as a delegated field: no column, `field.is_delegated()`, `ModelSchema::delegated_fields()`, `ModelSchema::delegations`. The child's own fields win over the parent's.
- Read, written, searched and ordered as if they were the child's own; reads cost one extra query per parent, searches compile to `partner_id IN (SELECT ...)`.
- Creating children creates their parents in the same batch: one create call (one INSERT per 10,000 rows) for all parents, then one for the children. A row that already gives `partner_id` reuses that parent and writes the delegated values on it.
- Deleting a child leaves its parent in place; deleting the parent deletes the child (`ON DELETE CASCADE`).

### Abstract models and mixins (`AbstractModel`, `_inherit`)

```rust
ModelDefinition::new("mail.thread", "Email Thread").abstract_model()
ModelDefinition::new("project.task", "Task").inherit("mail.thread")      // a new model taking a mixin
ModelExtension::new("res.partner").inherit("mail.thread")                // an existing model taking it

#[model(name = "mail.thread", description = "Email Thread", abstract_model)]
#[model(name = "project.task", inherit = MailThread::NAME)]
#[extend(model = Partner::NAME, inherit = MailThread::NAME, inherit = ActivityMixin::NAME)]
```

- An abstract model has no table, no records and no reflection; it is not in `Registry::models`. Other modules may extend it like any model (its new fields reach every model inheriting it).
- A model inheriting it gets the fields it lacks (its own definitions win), those of the abstract models the mixin inherits too, owned by the modules that declared them on the mixin (so their labels are exported by those modules). `ModelSchema::inherit` lists every mixin taken, `inherits_from("mail.thread")` asks.
- Methods declared on the abstract model, with the overrides registered on it, become methods of each inheriting model, which may override them in turn (`#[override_of]` on the model): the call order is the model's overrides, then the mixin's, then the original. A model declaring a method of the same name keeps its own. A named permission declared on the mixin (`mail.thread.post`) becomes the inheriting model's (`res.partner.post`).

### Hierarchies (`_parent_store`)

```rust
ModelDefinition::new("product.category", "Category").parent_store()          // parent_id
ModelDefinition::new("account.group", "Group").parent_store().parent_name("group_parent_id")
#[model(name = "product.category", parent_store)]
#[model(name = "account.group", parent_store, parent_name = "group_parent_id")]
```

The parent field must be a stored many2one to the model itself. The ORM adds `parent_path` (`"1/5/12/"`, with a `text_pattern_ops` index) and maintains it: one UPDATE after each create batch; on a move, one cycle check and one UPDATE rewriting all moved subtrees at once. Enabling `parent_store` on an existing table computes every path with one recursive query during schema sync. `parent_path` cannot be written.

```json
[["id", "child_of", 5]]              // 5 and its descendants: parent_path LIKE '1/5/%'
[["id", "parent_of", [12, 14]]]      // the records and their ancestors: id IN (ids in their paths)
[["categ_id", "child_of", 5]]        // on a relational field, the comodel's hierarchy
```

Searches read the paths of the given ids (one query) and rewrite the condition before compiling it, so the prefix search uses the index.

### Record names

```rust
ModelDefinition::new("account.account", "Account").rec_name("code")   // #[model(.., rec_name = "code")]
```

Searches and counts skip archived records (`active` false) unless the domain mentions `active`, `SearchOptions::include_archived()` is set, or the context's `active_test` is off; either switch alone shows them. `environment.search_count(model, domain, &options)` takes the same options as `search`, with `count_limit` to stop counting early.

`rec_name` defaults to `name` when the model has it. `environment.display_names(model, ids)` returns it for many2one values (`"<description> #<id>"` when the model has none, archived records included, one query); `environment.name_search(model, query, limit)` searches it with `ilike`. The server's many2one values and `name_search` endpoint use both.

### Constraints

```rust
ModelDefinition::new("product.item", "Product")
    .constraint("discount_below_price", &["price", "discount"], Arc::new(DiscountBelowPrice))
    .check("positive_price", "price >= 0", Product::NEGATIVE_PRICE)
```

- Rust constraints implement `ModelConstraint::check(&[FieldValues])`. After a create or a write touching one of the declared fields, one read loads `id` and those fields for the affected records and every triggered constraint runs in the same transaction; an error rolls everything back as a validation error. Extensions add constraints with `ModelExtension::constraint` or `RegistryBuilder::constraint`.
- SQL checks become `CHECK` constraints at schema sync; a violation is reported as a user error with the check's message, a `CodeTerm` translated into the user's language (the module lists it in `code_terms()`).

```rust
#[model(name = "res.partner", check(name = "email_has_at", sql = "email LIKE '%@%'", message = Partner::INVALID_EMAIL))]
pub struct Partner { .. }

#[methods]
impl Partner {
    #[constraint(fields = ["name"])]
    fn check_name(records: &[FieldValues]) -> Result<(), CrisolError> { .. }
}
```

### Owner and permissions

```rust
ModelDefinition::new("sale.order", "Sales Order").owner("user_id").company("company_id")
#[model(name = "sale.order", owner = "user_id", company = "company_id")]
#[extend(model = Job::NAME, owner = "user_id")]
```

`owner` names the stored field holding the user who owns a record, for the `own` permission scope (`create_uid` when unset; `res.users` declares `id`). `company` names the stored many2one holding the record's company: the multi-company rule and the `company` scope use it, and a model without one belongs to no company, whatever its fields are called. The registry refuses an owner that is not stored and a company that is not a stored many2one; an extension may declare either for the model it extends. Model methods take a named permission with `#[api(write, permission = "sale.order.confirm", description = "Confirm the quotation")]` (`MethodDefinition::permission`); the description is what the permission screens show for that operation, and comments are never read as data; see `docs/08-permissions.md` for how environments enforce permissions (`with_access_policy`, `as_superuser`, `ensure_operation`, `field_access`) and how modules observe changes (`RegistryBuilder::change_observer`).

### Transient models

```rust
ModelDefinition::new("res.config.settings", "Config Settings").transient()
#[model(name = "res.config.settings", transient)]
```

the `TransientModel`: records for wizards and settings. Creating records of a transient model deletes its rows written more than `TransientVacuum::MAX_AGE_HOURS` (1) ago, through the ORM as the superuser; `TransientVacuum::vacuum_all` cleans every transient model.

### Tracked fields

```rust
FieldDefinition::char("email").tracking(1)                 // #[field(tracking = 1)]; #[field(tracking)] is 100
ModelExtension::new("res.partner").tracking("email", 1)     // tracks a field another module declared
```

the `tracking=`: the field's changes are logged in the chatter of models inheriting `mail.thread` (`docs/11-messaging.md`), in the order of the number. The ORM only keeps the flag; `mail` reads it.

### Record observers

`RecordObserver` (`RegistryBuilder::record_observer`) is told about the records of the models it `observes` as the public API creates (`created`, after the rows exist, with the values they were created with), writes (`written`, with each record's values of its `previous_fields` that the write gave, read before the write as the superuser) and deletes them (`unlinking`, before the rows go). It runs after the access checks, in the caller's environment, inside the same transaction, whoever calls (the API, a job, another module): the overrides of `create`, `write` and `unlink` in a mixin. Writes and creations the ORM does on its own (delegated parents, one2many children, recomputations) are not observed. `mail` uses it for the chatter and `base` to activate languages. There is no generic audit log: tracked fields of `mail.thread` models are the history.

### Settings parameters

`config_parameter = "key"`, `implied_group = "module.group"`, `group = "module.a,module.b"` and `default_model = "model"` (builder: `.config_parameter(..)`, `.implied_group(..)`, `.group(..)`, `.default_model(..)`; XML-only modules: attributes of the declared `<field>`) tell `res.config.settings` where a setting is saved (`docs/09-settings.md`). `group` and `implied_group` are only accepted on boolean and selection fields.

### Other options

`order = "name, id desc"` (default order: the fields, each with `desc` and `nulls first` or `nulls last` when needed; a term that cannot be read fails the build, and one that names no stored or related field fails the registry), `unique = "company_id, code"` (unique index, may repeat), `description = ".."`.

Searches take the same order typed: `SearchOptions::new().order(Order::by("name").then_by_descending("id"))`. `Order::parse` is for text that comes from outside, such as a request.

A `#[model]` type also carries `NAME` (the model, `"sale.order"`) and `TABLE` (`"sale_order"`): code names models through `SaleOrder::NAME` instead of spelling them, and the few SQL statements a crate writes on its own tables quote `SaleOrder::TABLE` with `SqlIdentifier`. `#[model]` and `#[extend]` also give every field a `FIELD_<NAME>` constant (`SaleOrder::FIELD_PARTNER_ID` is `"partner_id"`), so SQL names its columns through constants and `SqlIdentifier::quote` (or `quote_all` for several) and never spells an identifier inside the SQL text; the magic columns are `ModelSchema::ID`, `CREATE_DATE`, `WRITE_DATE`, `CREATE_UID` and `WRITE_UID`, and a column a module adds to a kernel model the kernel's SQL reads is a constant of that model (`Job::USER_ID`, `Grant::GROUP_ID`). The only SQL with fixed identifiers reads PostgreSQL's own catalogs (`information_schema`, `pg_constraint`), as complete statements kept in named constants.

## Environment

- **Superuser.** `environment.as_superuser(async |environment| { .. }).await` runs a block as the superuser; it is the only way in and out, so a `?` inside cannot leave the environment in sudo.
- **External identifiers.** A record of a data file is named `module.name`, an `ExternalIdentifier`. Code declares the ones it uses as constants, checked at compile time: `const PERU: ExternalIdentifier = ExternalIdentifier::from_static("base.pe")`; text that comes from outside goes through `ExternalIdentifier::parse`. `environment.reference(&Self::PERU)` answers the record id, read as the superuser, or an error; `reference_optional` answers `None` instead, and `reference_in(model, &identifier)` only a record of that model. `ExternalIdentifierStore` reads and registers the rows of `ir.model.data`.
- **Services.** The server and the job workers begin environments with `Environment::begin_with(registry, pool, &services)`: `EnvironmentServices` holds the attachment store, the PDF engine, the message translator and the language loader of the process.
- **Domains in Rust.** Fixed domains use the typed constructors, `Domain::equal("state", json!("draft")).and(Domain::is_in("id", json!(ids)))`, `.or(..)`, `Domain::later_than`, `since` and `until` for moments, and `Domain::condition(path, DomainOperator::X, value)`; JSON domains (`DomainParser`) are for the API and data files.
- **JSON values.** `Value::from_json(kind, json)` reads API and data JSON into a value of a field kind.
- **Grouping.** `environment.read_group(model, &domain, &GroupBy::parse("date_order:month")?, &["amount_total"])` answers one `GroupRow` per value, empty values last. `read_group_combinations(model, &domain, &[GroupBy::field("country_id"), GroupBy::field("state")], &aggregates)` groups by several fields at once, one `GroupCombination` per combination of values that has records, ordered field by field; with no field it answers the totals as one combination.

## Extension points

What a module registers in `register(&self, registry)` besides models, extensions and methods:

| Registration | What it is for |
|---|---|
| `registry.record_observer(Arc::new(X))` | react to created, written and deleted records (chatter, language activation) |
| `registry.change_observer(Arc::new(X))` | be told a model changed, whoever changed it (permission caches) |
| `registry.defaults_provider(Arc::new(X))` | defaults stored as data (`ir.default`) |
| `JobHandlers::register(registry, X)` (`crisol-hooks`) | a background job handler, under `X::name()` (`docs/10-jobs.md`) |
| `registry.view_processor(Arc::new(X))` | change the arch of views before the client gets them: base labels the tax ID and orders address fields |
| `Routes::register(registry, X)` (`crisol-hooks`) | an HTTP endpoint under `/api/v1` (`ModuleRoute`, with its `contract()` for the OpenAPI document): signup links, the second factor (`docs/03-api.md`) |
| `registry.precision_provider(Arc::new(X))` | read the digits of named decimal precisions (`digits = "Product Price"`); base registers `decimal.precision` |
| `registry.provide(X)`, `registry.contribute(X)` | a typed service a kernel crate looks up with `registry.service::<X>()` (the last module to provide it wins), or one more item of the list `registry.contributions::<X>()`; `crisol-security` finds its `IdentityProvider`, `SessionObserver`s, `RuleExtension`s and the models that change permissions this way (`Identities::register`, `SessionObservers::register`, `RuleExtensions::register`, `PermissionGeneration::register`: `docs/08-permissions.md`) |
| `registry.constraint(model, ..)`, `registry.override_method(model, method, ..)` | a constraint or a method override on a model by name, when no `#[extend]` type carries it |

## Macro checks

`#[model]`, `#[extend]` and `#[methods]` reject at compile time, pointing at the offending option: unknown options, a `store` without `related` nor `compute`, `readonly = false` on a field that is not a stored computed field, `inverse = Type` or `search = Type` without `compute` (or `search` with `store`), `related` combined with `compute`, `aggregate`, `default` or `translate`, `translate` on anything but `String`/`Html` (or on selection and computed fields), `max_bytes`, `max_width` or `max_height` outside `Image` fields, a one-field `related` on anything but an `Image`, defaults that do not suit the type (`today()` on a `String`), `inherits` not written `"model:link"` or with a link that is not a `Many2one`, `parent_store` without a `Many2one<Self>` parent field, `parent_name` without `parent_store`, `rec_name` naming no field (unless the model inherits), malformed `check(..)`, and `#[constraint]` functions with the wrong signature or no fields.
