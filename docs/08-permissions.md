# 08 · Permissions

Crisol's permission engine follows Odoo 19/20's groups, `ir.model.access`, `ir.rule` and `ir.access`, and adds what they lack: grants to single users, explicit restrictions, access per field and per named action, and an answer to "why" for any decision. Everything is enforced by the ORM on every path, compiled to one SQL predicate per user, model and operation, and cached.

## Data model

| Model | What it holds |
|---|---|
| `res.groups` | Groups: `name`, `privilege_id`, `sequence`, `comment`, `share`, `implied_ids`, `user_ids`. |
| `res.groups.privilege` | One line of the user form, whose options are its groups, lowest first (Odoo 19). `category_id` is its application. |
| `ir.module.category` | Applications privileges are grouped by (User types, Master Data, Administration...). |
| `crisol.grant` | A permission: `model` (or `*`), `effect` (`allow`, `restrict`, `deny`), subject (`group_id`, `user_id`, or neither for everyone), `operations`, `scope`, `related_field`, `domain`, `active`, `note`, and `imported_from` for the grants an import created. `perm_read`, `perm_create`, `perm_write`, `perm_unlink`, `perm_archive`, `perm_export`, `perm_import` and `perm_print` are one checkbox per standard operation, as Odoo's `ir.model.access`: computed from `operations` and written back to it (`GrantOperationFlag`), keeping its named operations. |
| `crisol.field.access` | `hidden`, `readonly` or `editable` for a field (`model` and `field` names) of a model, for a group, a user or everyone. `field_id` points at the field's `ir.model.fields` record, kept from the names by `FieldAccessLink` in the same transaction, so the field's form lists its entries (`access_ids`). Groups list their permissions and field access (`grant_ids`, `field_access_ids`). |
| `crisol.permission.state` | The permission generation, see "Cache". |

## Operations

`read`, `create`, `write`, `unlink`, `archive` (writing `active` alone), `export`, `import`, `print`, and the named operations of model methods:

```rust
#[api(write, permission = "sale.order.confirm")]
async fn action_confirm(environment: &mut Environment, records: RecordSet, arguments: Value) -> Result<Value, OrmError> { .. }
```

A grant gives `confirm` on `sale.order` with `operations = "read,write,confirm"`; `*` gives every operation. Methods without a named permission need `read` or `write` after their exposure. `GET /api/v1/permissions/operations/{model}` lists a model's operations.

## How a decision is made

1. **Subject**: the user and their groups (with `implied_ids`). One query per request.
2. **Operation**: a grant of the subject must give it. Without one the operation is refused on the whole model (`OperationDenied`).
3. **Records**: grants are combined with OR; restrictions (`restrict`: only records in scope) and prohibitions (`deny`: never records in scope) are combined with AND and always win. A prohibition without scope nor domain refuses the operation on the model. A search through a relation (`partner_id.city`, `line_ids any [...]`, a related or delegated field) only matches the comodel records the user may read: the subquery carries the comodel's read rule and the multi-company rule, and a comodel the user may not read at all matches nothing. One2many children written with their parent (`line_ids` in a create or a write), which the ORM creates in sudo, are first checked as the user's own creates of their model (`NestedWriteGuard`: the comodel's `create` operation and field access, at any depth).
4. **Fields**: hidden fields leave reads, searches, groupings, exports, metadata and views; read-only fields refuse writes. A user's own entries win over their groups', which win over everyone's; at the same level the most permissive wins. A search is checked at every segment of a condition's path (`partner_id.phone`), in `any` subdomains, behind related fields and in its order, each field against the access of the model it belongs to. Fields delegated from an `_inherits` parent (`res.users.phone` from `res.partner`) carry the parent's entries as well, the most restrictive level winning. Fields declared `sensitive` (password hashes, TOTP secrets, token digests) are hidden from every user whatever the entries say: only code running in `as_superuser` reads or writes them.

The multi-company rule (the model's company field, `#[model(company = "company_id")]`, empty or in the user's companies) applies on top, as before, to reads and searches and also after every create and write: a user cannot create a record in, or move one to, a company they are not in.

Every internal user may write their own `res.users` record (preferences); `group_ids`, `company_ids`, `company_id`, `partner_id`, `login` and `active` are read-only except for Access Rights managers (`group_erp_manager`). As in Odoo, a user's `company_id` must be one of their `company_ids` (a validation error otherwise, and a session falls back to the first allowed company), and two users never share a contact (`partner_id` is unique).

### Attachments

`ir.attachment` records point at any model (`res_model`, `res_id`), which no scope can follow, so base registers `AttachmentRule`, a `RuleExtension` (`RuleExtensions::register`: a predicate a module adds to every rule of one model compiled from its grants), with these rules for `ir.attachment`: public attachments for `read`, attachments of no record for their creator (every one for `base.group_system`), and the attachments of a record when the record passes the user's rule of its model (`read` for `read`, `export` and `print`; `write` for every other operation), one subquery per model whose rule limits records (`DocumentRule`, the same predicate as the `related` scope on a record reference). Models holding record references themselves are never documents of another one. `checksum`, `file_size`, `mimetype`, `res_field` and `access_token` are read-only for everyone, and only administrators (`base.group_system`) make an attachment `public`.

### Scopes

| Scope | Records |
|---|---|
| `all` | every record |
| `company` | the model's company field is the user's current company or empty (models that declare no company field: all) |
| `own` | the owner field is the user: `#[model(owner = "..")]`, else `create_uid`; `res.users` declares `id` |
| `related` | the record of the many2one `related_field` passes the same user's rule (read for `read`/`export`/`print`, write otherwise), like Odoo 20's `access` domain operator; up to four levels. When `related_field` is a record reference (an integer with a `model_field`, Odoo's `Many2oneReference`, such as `res_id` beside `res_model`), the record it names passes the user's rule of its model (`DocumentRule`): Odoo's rule that reading a document lets one read its messages, followers and activities |

`domain` limits any scope further. It is a JSON domain where `${user_id}`, `${partner_id}`, `${company_id}`, `${company_ids}`, `${group_ids}` and `${today}` are replaced. Domains are validated when they are written (model, fields, operators, operations), and `GET /api/v1/permissions/grants/{id}/review` shows the compiled SQL and whether PostgreSQL's plan reads the whole table. A stored permission that cannot be read (an unknown operation, effect or scope, or a domain that is not JSON) refuses every operation of its model with an error naming it; it is never skipped.

## Enforcement

The ORM checks an `AccessPolicy` (`crisol-orm`), implemented by `PermissionPolicy` (`crisol-security`), on its public API: `search`, `search_count`, `read_group`, `name_search`, `read`, `write` (with `archive`), `create`, `unlink`, method calls and `ensure_operation` (export, import, print, named operations). Searches add the predicate to their `WHERE`; reads, writes and unlinks check the ids with the company rule in the same query; creates and writes check the records after the change, in the same transaction. Display names of linked records are read as the superuser, as Odoo does.

An environment without policy is the superuser (installation, command line, tests). `environment.as_superuser(async |environment| …)` runs code as the superuser (the depth goes back down whatever the code answers); the ORM uses it for its own work (delegated parents, one2many children, recomputations).

The server builds the policy of every request; views lose hidden fields, mark read-only ones, and lose buttons whose method the user may not run and elements whose `groups="module.group"` they lack. Menus show the actions whose model the user may read, and only when they have no groups or the user has one of them; Technical Features (`base.group_no_one`), which every internal user has through Internal User, only counts in developer mode (`X-Crisol-Debug: 1`, `docs/03-api.md`), as in Odoo 19: base maps it to `Capability::DeveloperMode`. Settings ▸ Technical, Settings ▸ Translations and Users & Companies ▸ Groups and Privileges are reserved to it.

## Cache

Per process, `PermissionEngine` keeps the compiled grants, field access and rules per subject, company, language, day and model. Each entry belongs to a permission generation: `PermissionGeneration` increments `crisol.permission.state.generation` in the same transaction as any change to grants, field access or the models a module names when it registers it (base: groups and users, `PermissionGeneration::register`); the same list tells a request that changed one of them to keep its rules to itself, and every request reads it with its subject, so all processes recompile after a change. The identity provider reads the generation in the same statement as the user's groups (`PermissionState::current_generation`, and `SessionQuery::live_session` for the session of a request), so a cache entry never holds older groups under a newer generation. A request that changes permissions compiles from its own transaction and keeps those rules to itself until it commits.

With a warm cache a permission check costs no query: a search is one query, a read one check (merged with the company rule) plus the read.

## Explain and simulate

- `POST /api/v1/permissions/explain` `{ "user_id", "model", "operation", "record_id"? }` → the decision (`allowed`, `denied`), its reason (`granted`, `no_grant`, `prohibited`, `outside_scope`, `company`), the deciding grants and every grant of the model with whether it applies to the user, gives the operation and covers the record, plus the restricted fields.
- Explain Access (`crisol.access.explain`) is the same answer as a wizard: user, model, operation (or a named operation, `permission`: one of the permission names methods declare with `#[api(permission = ..)]`, which must be of the chosen model) and an optional record; Explain (`action_explain`, for readers of `crisol.grant`) fills the decision and its reason (translated selections), one line per permission of the model (`crisol.access.explain.line`: decides, applies to the user, gives the operation, covers the record), the deciding ones first, and the restricted fields (`crisol.access.explain.field`).
- `POST /api/v1/permissions/simulate` `{ "user_id", "models"? }` → per model, the operations the user may do (and which are limited to some records) and the restricted fields.
- `X-Crisol-Simulate-User: <id>` makes any request run as another user, for users who may read permissions and only as a user whose groups they all have; the transaction is always rolled back and write methods are refused, since their effects outside the database (mail, gateways) would not roll back. The user form's "See as this user" (`action_see_as`) turns it on in the web client and logs who looked as whom through `tracing`.

## Permission import

Data files named `ir.model.access.csv` or `ir.access.csv`, and `ir.rule`, `ir.access` or `ir.model.access` records in XML data files, are turned into grants when a module is installed; `crisol permission-import --module my_module files...` does the same on a database.

| Imported | Grant |
|---|---|
| `ir.model.access` row | `allow` grant of the group (everyone without group): read → `read`, write → `write,archive`, create → `create,import`, unlink → `unlink` |
| global `ir.rule` | `restrict` grant with the translated domain |
| group `ir.rule` | `allow` grant per group with the domain; its operations are taken out of that group's imported access grants on the model, as Odoo 20 merged them |
| `ir.access` with group / without | `allow` / `restrict` grant; `[(field, 'access', op)]` becomes the `related` scope |

Python domains are translated (`user.id`, `uid`, `company_ids`, `user.partner_id.id`, `user.company_id.id`, `user.groups_id.ids`, literals, tuples, `&`, `|`, `!`); a domain that cannot be translated leaves the grant inactive with the reason in `note`. Every imported grant records the kind of row it came from in `imported_from` (`model_access`, `record_rule`, `access`); a group rule narrows the grants marked `model_access`. Base 0.3.0 marks the grants imported before the field existed, recognized by their note. A group rule whose group has no access row on the model gives its operations and is reported for review.

## Screens

| Screen | URL | Menu |
|---|---|---|
| Users | `/crisol/users` | Settings ▸ Users & Companies ▸ Users |
| Groups | `/crisol/groups` | Settings ▸ Users & Companies ▸ Groups (developer mode) |
| Privileges | `/crisol/privileges` | Settings ▸ Users & Companies ▸ Privileges (developer mode) |
| Access rights: an editable list of the permissions, one checkbox per operation, searched and grouped by model, group or user (Odoo's `ir.model.access`) | `/crisol/access-rights` | Settings ▸ Technical ▸ Security ▸ Access Rights (developer mode, like every Technical menu) |
| Restrictions and prohibitions, the same list | `/crisol/restrictions` | Settings ▸ Technical ▸ Security ▸ Restrictions |
| Field access: the list of field restrictions, grouped by model (also the Access tab of a field's form) | `/crisol/field-access` | Settings ▸ Technical ▸ Security ▸ Field Access |
| Explain Access, a wizard in a dialog (also in the user form's gear; See as this user is a button of the user form) | `/crisol/access-explain` | Settings ▸ Technical ▸ Security ▸ Explain Access |

The user form's "Access Rights" tab shows the privileges of every application as Odoo 19 does (`<field name="group_ids" widget="user_privileges"/>`).

## Limits

- Grants on every model (`*`) take no domain nor related scope.
- A grant whose scope is no longer known (an old `team` or `shared` grant) covers no record.
- `print` is enforced when a report prints records (`docs/13-reports.md`) and decides which reports the Print menu lists.
- Access and validation errors of the engine are English messages; only constraint messages declared as code terms are translated.
