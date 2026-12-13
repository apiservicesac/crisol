# 07 · Translations

Crisol handles translations the way Odoo 19 does: every module ships gettext files with Odoo's comments and references, interface labels are records like any other, translated values live in `jsonb` columns keyed by language, and server messages are read from the files at runtime. A `.po` file written for Odoo reads the same in Crisol.

## Files

```
modules/sale/
└── i18n/
    ├── sale.pot          # template: every source text, empty translations
    ├── es.po             # Spanish, complete
    ├── es_419.po         # Latin American Spanish: only what differs from es.po
    ├── es_CL.po          # Chile: only what differs from es.po and es_419.po
    └── pt_BR.po
└── i18n_extra/           # optional, same names; read after i18n/ for each language
    └── es_PE.po
```

Compiled modules get `Module::translation_files()` (path inside the module and content) from `#[module(manifest = "manifest.toml")]`, which embeds every `.po` and `.pot` of both folders when the crate compiles (cargo notices changes to those files but not a new one: touch the module's `manifest.toml` after adding a file); XML-only modules (`--addons-path`) are read from both folders at run time. `ModuleTranslationFile::language()` is the file name without `.po`; a `.pot` has none.

## Entries

```po
#. module: base
#: model:ir.model.fields,field_description:base.field_res_partner__city
#: model_terms:ir.ui.view,arch_db:base.view_partner_search
msgid "City"
msgstr "Ciudad"

#. module: base
#. odoo-python
#: code:crates/crisol-server/src/responses/value_labeler.rs:0
msgid "None"
msgstr "Sin valor"
```

- `#. module: base` (or `#. modules: a, b`) names the module; other `#.` lines are comments, among them `odoo-python` (a server message) and `odoo-javascript` (a web client message).
- `#:` lines are references, one per line, sorted code, model, model terms:
  - `model:<model>,<field>:<xml id>` — the whole value of a translatable field of a record found by its external identifier: `model:res.country,name:base.pe`, `model:ir.ui.menu,name:base.menu_contacts`, `model:ir.actions.act_window,name:base.action_partners`.
  - `model_terms:<model>,<field>:<xml id>` — one term inside a field translated by terms: `model_terms:ir.ui.view,arch_db:base.view_partner_form`.
  - `code:<path>:0` — a message of the source code (the line is always 0, so moving code leaves the files unchanged).
- `#,` flags, `msgctxt`, multi-line strings and C escapes are read and written; obsolete `#~` entries are skipped; plural forms are refused (Odoo has none).
- When the module has a template, each `.po` takes its comments and references from the `<module>.pot` of its folder (`.po` comments get outdated), and entries whose source the template no longer has are obsolete and ignored. An entry with its own `msgctxt` keeps its own references.

`PoReader` and `PoWriter` (crate `crisol-loader`) read and write this format; strings are wrapped at 78 columns and split after line breaks, as Odoo exports them.

## The language chain

A language is the union of several files, later files overriding earlier ones (Odoo's `get_base_langs`):

| Language | Files read, in order |
|---|---|
| `es_PE` | `es.po`, `es_419.po`, `es_PE.po` |
| `es_ES` | `es.po`, `es_ES.po` |
| `es_419` | `es.po`, `es_419.po` |
| `zh_HK` | `zh.po`, `zh_TW.po`, `zh_HK.po` |
| `pt_BR` | `pt.po`, `pt_BR.po` |

Every Spanish but Spain's and `es_419` itself reads `es_419.po` after `es.po`. For each file name, `i18n/` is read before `i18n_extra/`. `TranslationFileChain::languages` and `TranslationFileChain::files` implement the rule.

## Storage

- **Record values** (`model:`): translatable fields (`FieldDefinition::translate()`, `#[field(translate)]`) are `jsonb` columns keyed by the full code of each active language: `{"en_US": "Peru", "es_PE": "Perú"}`. `en_US` is the source. Reads fall back from the language to its base, then `en_US` (`docs/06-orm-reference.md`).
- **Terms** (`model_terms:`): fields translated by terms (`translate_terms()`, `#[field(translate = "terms")]`), today `ir.ui.view.arch_db`, keep one complete value per language built from the `en_US` one by replacing each term. A term is a run of text together with the inline elements inside it (`Fill the <b>address</b>`), written as XML, or the value of a translatable attribute (`string`, `help`, `placeholder`, `title`, `confirm`, `aria-label`, `data-tooltip` and the rest of Odoo's list); `<script>`, `<style>` and `<title>` are skipped, `<attribute name="string">` of view extensions is translated (`ArchTerms`). Writing the `en_US` value drops the other languages; the next import rebuilds them from the new terms.
- **Server messages** (`code:`) are not stored: `TranslationCatalog` parses every module's files once and `code_message` reads the chain at each call. A message is declared where the code uses it, `CodeTerm::new("base", "None", file!())`; `crisol_server::ServerMessages::ALL` lists the server's and `Module::code_terms()` each module's (the messages of its constraints, such as `WindowAction::MESSAGES`). A message for the user is translated where it is raised, as Odoo's `UserError(_(...))`: `environment.user_error(Self::TERM)` (or `UserMessage::new(Self::TERM).argument(value)` for a `%s`) gives a `CrisolError::UserError` in the environment's language; a model constraint, which has no environment, answers the `UserMessage` and the ORM translates it. Translations are never looked up by their English text.

- **Messages written into records** (a chatter note, an email subject): `environment.translate(&term)` answers a code term in the environment's language, Odoo's `_()`. The server and the job workers give their environments the catalog (`Environment::with_translator`, `MessageTranslator`); without one (tests, the command line) the English source is written.

Nothing like Odoo's former `ir.translation` table exists.

## Interface labels are records

At every install and update, `ModelReflector` writes the registry into:

| Model | One record per | Translatable | External identifier |
|---|---|---|---|
| `ir.model` | model | `name` (its description) | `<module>.model_res_partner` |
| `ir.model.fields` | field of every model | `field_description`, `help` | `<module>.field_res_partner__city` |
| `ir.model.fields.selection` | option of a selection field | `name` | `<module>.selection__res_country__name_position__before` |

The identifier exists in every module that declares or extends the model, or declares or redefines the field (a field seen through delegation inheritance belongs to the modules of the parent field). Labels are written in `en_US`; unchanged records are not written again.

Menu names (`ir.ui.menu.name`) and window actions (`ir.actions.act_window.name`, `help`) are translatable fields too. The server reads all of them from the database in the user's language: `GET /fields` (labels, tooltips, option labels), `GET /navigation`, `GET /views/{type}` (the arch of each view in the user's language, extensions applied), and `read_group` labels. Records of models without reflection keep their declared labels.

## Import

`TranslationImporter` collects the `model:` and `model_terms:` entries of the chain of every module and language it is given, and saves them in bulk:

- `model:` — one `UPDATE` per model and field: the identifiers are resolved against `ir.model.data` and `{"es_PE": ".."}` is merged into the column with `jsonb ||`. Records whose value is empty stay empty; unknown models, fields or identifiers are skipped.
- `model_terms:` — the records are read once per model and field; each `en_US` value is translated term by term for every imported language, starting from the translations the record already has (paired term by term), and only the languages that change are merged in.

`ir.model.data.noupdate` decides what an import may overwrite:

| Mode | Normal records | `noupdate` records |
|---|---|---|
| `TranslationOverwrite::UpdatableRecords` (install, update, activation) | replaced | keep the translations they have, get the missing languages |
| `TranslationOverwrite::Everything` (`language-install --overwrite`) | replaced | replaced |

Data files mark records `noupdate` with `<data noupdate="1">` (or on the root): they are created once and later updates neither write them nor overwrite their translations.

### When it runs

- **Module install or update** (`ModuleInstaller`, `crisol module-install`): after the schema and the reflection, for each module in dependency order, its data files load, then its terms for every active language. Records the updated modules no longer ship are deleted at the end (`docs/09-settings.md`). When a module activates a language through its data (as `l10n_pe` does with `es_PE`), the modules loaded before it get their terms in that language too.
- **Language activation through the API**: writing `active = true` on `res.lang` loads the terms of every installed module for the languages that were inactive.
- **Command line**: `crisol language-install es_PE,pt_BR [--overwrite]` activates the languages and loads every installed module's terms for them.

Only active languages get translations; the language of a user should be active.

## Export

```
crisol i18n-export base > modules/base/i18n/base.pot
crisol i18n-export base --lang es > modules/base/i18n/es.po
crisol i18n-export base --lang es_419 > modules/base/i18n/es_419.po
crisol --addons-path ./addons i18n-export my_module
```

The export needs no database. It lists, for the module:

- the labels of the models and fields it declares or extends, and of their selection options (`model:ir.model…`, `model:ir.model.fields…`, `model:ir.model.fields.selection…`);
- the translatable values of the records its data files create **or write**, with the values all data files leave (menus, actions, countries; a localization module's file lists the base records it writes, so it can translate them);
- the terms of its views (`model_terms:ir.ui.view,arch_db:…`);
- the server messages declared for it, by the server or by the module's `code_terms()` (`code:`).

Entries are grouped by source text and sorted. With `--lang`, translations come from the module's current files of exactly that language (`i18n/<lang>.po`, then `i18n_extra/<lang>.po`), by reference and source first, then by source. A file of a base language (`es`) lists every entry, translated or not; a regional one (`es_419`, `es_PE`) only the entries it translates, which keeps it to what differs. The header carries no dates, so exporting twice gives the same file.

Two records with the same source translated differently (state names such as "Western" in several countries) get an entry each: the most common translation without context, the others with `msgctxt` set to their first record. Odoo's reader handles them, since it reads translations per reference. A translation equal to its source is kept (Odoo drops it), because in a regional file it overrides a different base translation.

## A localization module overriding Spanish

`l10n_pe` turns `es_PE` on and ships:

```
modules/l10n_pe/i18n/
├── l10n_pe.pot   # its field labels and the base records its data writes (departments, PEN)
├── es.po         # its labels in Spanish
└── es_PE.po      # Peru's own names, overriding base's Spanish
```

```po
#. module: l10n_pe
#: model:res.country.state,name:base.state_pe_12
msgid "Junin"
msgstr "Junín"
```

Modules load in dependency order and later modules win, so for `es_PE` the department reads `Junín` (from `l10n_pe/i18n/es_PE.po`) instead of base's `Departamento de Junín` (from `base/i18n/es.po`), while `es_MX` keeps base's name. Base's own regional choices live in `base/i18n/es_419.po` (exchange "tasa" instead of "tipo", "reportes"), read by every Latin American Spanish.

## Writing a new module's translations

1. Declare labels in English in the models, data files and views.
2. `crisol i18n-export my_module > i18n/my_module.pot` (from a checkout: `make -s crisol ARGS="i18n-export my_module" > modules/my_module/i18n/my_module.pot`, `-s` keeping make's own lines out of the file; the module must be in the binary's catalog or the addons path).
3. Translate in a copy named after the language (`es.po`), or with any gettext tool.
4. After changing the code, export again with `--lang es` to refresh references and keep the translations; untranslated new entries appear with an empty `msgstr`.
5. Install or update the module; active languages get the terms.

## Upgrading older databases

Fields that become translatable are converted at schema sync (`{"en_US": <old text>}`). Views now store `arch_db`; databases created before keep an unused `arch` column with `NOT NULL`, which blocks creating new views: drop it (`ALTER TABLE ir_ui_view DROP COLUMN arch`) or recreate the database.
