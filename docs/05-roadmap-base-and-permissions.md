# 05 · Roadmap: full base and granular permissions

Approved on 2026-12-05: integrate everything from the Odoo 19 `base` + `contacts` + `base_setup` inventory, and the Crisol permission system that goes beyond Odoo 20's `ir.access`. Every phase lands as granular commits (one logical change each) and keeps `make test`, `make lint` and `make web-check` green.

## Module architecture (rule)

Crisol follows Odoo's layering: a global core and inheritable modules. Nothing in `base` or in the business applications is tied to a country.

| Layer | Modules | Holds |
|---|---|---|
| Core | `base` | Global models and data: partners, users, companies, Odoo 19's countries, states, currencies and languages, security, technical models |
| Applications | `contacts`, `product`, `sale`, `purchase`, `stock`, `account` | Global business flows, extensible by inheritance |
| Localization | `l10n_<cc>` (e.g. `l10n_pe`) | Country data and fields (prefixed `l10n_<cc>_`), identification types, taxes, chart of accounts |
| Country services | `l10n_<cc>_edi` (e.g. `l10n_pe_edi`) | Electronic invoicing and authority integrations (SUNAT), on top of `account` and `l10n_<cc>` |

Defaults in the core are neutral (language `en_US`, timezone `UTC`, main company in USD without a country); a localization module adapts them when installed.

## Phase 2.0 · ORM foundations

What the rest needs from the ORM.

- [x] Delegation inheritance (Odoo `_inherits`): `res.users` → `res.partner`, `res.company` → `res.partner`; create, read, write and search through parent fields.
- [x] Related fields (`related = "partner_id.lang"`), stored and not stored.
- [x] Hierarchies: automatic `parent_path` and the `child_of` / `parent_of` domain operators.
- [x] New field kinds: `html` (sanitized), `binary` and `image` (attachment backed), `properties`.
- [x] Translatable `char` and `text` fields (one value per language).
- [x] Dynamic defaults (current user, current company, today) and `ir.default`.
- [x] Record names (`_rec_name`, display name) and model constraints (`#[constraint]`).
- [x] Macro support for all of the above.

## Phase 2.1 · Attachments and images

- [x] `ir.attachment` with a content-addressed file store (disk; S3 later behind the same trait); binary and image fields stored as attachments with `res_field`; MIME types detected from the content; garbage collection of unreferenced contents (`crisol attachment-gc`, and daily in base's auto-vacuum since 2.5).
- [x] Image fields with server-side thumbnails (1920, 1024, 512, 256, 128) on contacts, users (through their contact) and companies (logo); generated initial avatars.
- [x] Upload and download endpoints with caching and attachment access rules; image, binary and attachment widgets, avatars in lists, kanban and the user menu, and the attachments of a record in the web client.

## Phase 2.2 · Localization data

Global data lives in `base`; what only one country needs (codes, fields, its language and currency turned on) lives in its `l10n_<cc>` module, which writes on the `base` records by external id. Data sources and licenses are listed in `THIRD_PARTY_NOTICES.md`.

- [x] Countries, states, country groups, currencies and languages with Odoo 19's codes, names, symbols, formats and external identifiers (`base.pe`, `base.PEN`, `base.state_pe_15`, `base.lang_es_PE`); earlier identifiers are renamed on update, keeping their records (`docs/09-settings.md`). A test refuses invisible characters in data and `.po` files.
- [x] States: Odoo's subdivisions; Peru departments with their INEI ubigeo code (`l10n_pe`).
- [ ] Peru provinces and districts (INEI ubigeo) in `l10n_pe`.
- [x] Currencies with symbols, decimals and unit names; rates by date and company.
- [x] Languages with date, time and number formats.
- [x] Translated names of countries, states, country groups and currencies as `model:` entries of the modules' `.po` files (`docs/07-translations.md`); Peru's department names are `l10n_pe`'s `es_PE.po` overrides.

## Phase 2.3 · Permission engine

Described in `docs/08-permissions.md`.

- [x] Groups (`res.groups`) and privileges by application (`res.groups.privilege`), Odoo 19/20 compatible.
- [x] Grants to groups or users, with operations (read, create, write, unlink, archive, export, import, print and module actions).
- [x] Scopes: all, company, own, related document; validated custom domains.
- [x] Explicit restrictions that always win.
- [x] Field access: hidden, read-only, editable, per group or user.
- [x] Named action permissions; buttons hidden automatically.
- [x] Compiled, cached SQL predicate per user and model.
- [x] Explain ("why") and simulate user.
- [x] Import from Odoo `ir.model.access`, `ir.rule` and `ir.access`.
- [x] Web client: permission matrix, field matrix, explain, user form with privileges.

Approvals, conditions, delegations, validity windows, teams and shared records were built and then removed to keep the engine small.

## Phase 2.4 · Base models and screens

- [x] Contacts: full `res.partner` (address, type, function, tags, industry, language, website, notes, bank accounts, commercial partner), `res.partner.category`, `res.partner.industry`, `res.bank`, `res.partner.bank`.
- [x] Users through delegation, devices and sessions (`res.device`, `res.device.log`), API keys (`res.users.apikeys`, Bearer authentication), login log (`res.users.log`), user settings (`res.users.settings`, one per user, `res_users_settings_id`).
- [x] Company through delegation, logo, address, bank accounts, branches, report layout fields.
- [x] Technical: full `ir.sequence` (date ranges, interpolation), `ir.ui.menu`, `ir.actions.act_window`, `ir.ui.view` (mode, active), `ir.filters` (favorites), `ir.module.module` metadata, `ir.model.data` noupdate, `ir.model` and `ir.model.fields` reflection, with their screens.
- [x] Technical: `ir.config_parameter` with Odoo 20's typed reads and writes, `ir.default` applied at create, transient models (`docs/09-settings.md`).
- [x] Settings mechanism (`res.config.settings` with Odoo's five kinds of fields, `execute`, module install and uninstall from the settings) with one inheritable view where each module adds its `<app>`; General Settings (`base_setup`) in base; the settings form in the web client.
- [x] Views, menus and Spanish translations matching Odoo 19 Contacts and Settings: the menu tree with Odoo's identifiers and sequences (Currencies and Currency Rates under Contacts ▸ Configuration ▸ Localization until Invoicing), and records a module no longer ships deleted on update.

- [x] ORM: computed fields stored or computed on read (Odoo's `store`), writable through an inverse or as stored writable fields, searchable through a search method, depending on fields of linked records; selections whose options a method gives; onchange (`docs/06-orm-reference.md`).
- [x] Contacts as Odoo 19: Person / Company (`company_type`), languages (active ones, taken from the company) and timezones as selections, addresses laid out by the company's country and the tax ID named after it.
- [x] Apps with Odoo 19's Activate, Upgrade and Uninstall (with the confirmation of the modules that go too); My Preferences with Odoo 19's API key flow (identity check, description and duration, the key shown once).

- [x] Computes and inverses that read other records (model methods, `docs/06-orm-reference.md`), and with them Odoo 19's `active_lang_count`, `tz_offset` (timezone mismatch widget), duplicate tax ID and company registry warnings on contacts, company rates editable both ways and the current rate of currencies; `active_test` in action contexts (Currencies shows inactive ones); Log out from all devices and Add a language in My Preferences; one2many kanbans with Add and line dialogs, colored tags and many2many lists; Learn More, Module Info and Show All in Apps; named operations in Explain Access.

Left for later: translation import, export and Application Terms in the interface (the `crisol i18n-export` command covers export), import settings (once an import module exists). The document layout came with the reports (phase 2.8).

## Phase 2.5 · Jobs and scheduled actions

Described in `docs/10-jobs.md`.

- [x] `crisol-jobs`: `crisol.job` queue with `SKIP LOCKED` claims, retries with a growing wait, outbox (jobs exist once their transaction commits), timeout, stuck-job recovery, graceful shutdown; handlers registered by modules by name.
- [x] `ir.cron` and `ir.cron.trigger` like Odoo 19 (next call per interval unit, failure count and auto-deactivation, Run Manually), crons generating jobs; `crisol serve --role web|worker|all`.
- [x] Base's auto-vacuum (`base.autovacuum_job`): transient records, attachment contents, expired sessions and devices, device and login logs, expired API keys, old triggers, finished jobs.
- [x] Settings ▸ Technical ▸ Automation: Scheduled Actions, Scheduled Actions Triggers and Jobs, in Spanish from Odoo 19's wording.

## Phase 2.6 · Messaging

Described in `docs/11-messaging.md`.

- [x] ORM: abstract models and mixin inheritance (`abstract_model`, `inherit`), tracked fields, record observers, record references followed by the `related` permission scope, messages of modules translated at runtime.
- [x] Messages, notes, followers, subtypes, tracked changes, activities and notifications (`mail.*`) like Odoo 19's `mail`, their access derived from the record's; contacts with the chatter and activities.
- [x] Chatter in the web client (Send message, Log note with mentions and attachments, followers and subtypes, activities with their planning dialog), the systray's activity menu and inbox counter, the Inbox and My Activities pages; polling until the real-time bus.
- [x] Outgoing mail through SMTP (`ir.mail_server` with Test Connection, `lettre`), the `mail.mail` queue sent by a scheduled action with retries, `mail.template` behind a renderer the reports phase replaces, email notifications by the user's preference.
- [x] `auth_signup`: Invite New Users in General Settings, invitation and password reset emails with expiring signup links, Reset Password on the login page.
- [x] Settings ▸ Technical ▸ Email, Discuss and Activities with Odoo 19's menus, in Spanish from Odoo 19's wording.

Left out, as Odoo's Discuss app and gateway: channels, chat, calls, livechat, incoming mail, aliases, bounces, blacklist, activity plans and chaining, portal sign up.

## Phase 2.7 · Phone, SMS, sign-in security and enrichment

Described in `docs/12-phone-sms-and-sign-in.md`.

- [x] Phone number validation and formatting: `phone_validation` with libphonenumber's metadata, `mail.thread.phone` (`phone_sanitized`, `phone_mobile_search`) on contacts, the international format written by the contact form's onchange.
- [x] SMS through a provider-agnostic gateway: `sms.sms` queue sent by a scheduled action with retries, `sms.template`, the Send SMS dialog logging in the chatter, SMS notifications, a generic HTTP provider and a log only provider set in General Settings ▸ Contacts.
- [x] Two-factor authentication (TOTP): `auth_totp` (activation with a QR code, login's second step, trusted browsers for 90 days, rate limits, disabled by administrators) and `auth_totp_mail` (enforcing policy with codes by email, security update emails, invitations).
- [ ] Passkeys (`auth_passkey`): pending, see `docs/12-phone-sms-and-sign-in.md`.
- [x] Contact enrichment from SUNAT/RENIEC instead of Odoo's paid IAP services: Look up RUC/DNI on the contact form, from the company's query service set in General Settings ▸ Peru (`l10n_pe`).

Odoo-only paid services (IAP partner autocomplete, Snailmail, Odoo SMS credits) are replaced by the equivalents above; they cannot be reproduced as such.

## Phase 2.8 · Reports

Described in `docs/13-reports.md`.

- [x] `crisol-qweb`: a QWeb engine compatible with Odoo 20 (directives, Python expressions evaluated by Crisol, Markup escaping, `t-call` with its content, `t-lang`, errors naming the template and the element) and Odoo's inline templates; `<template>` in data files and `ir.ui.view` of type `qweb`, extended by `xpath`, compiled once per change of the views.
- [x] Templates over records with Odoo's prefetching, `ir.qweb.field` formats (numbers, amounts, dates in the user's timezone, contacts, images) and helpers (`format_date`, `format_amount`, `image_data_uri`...).
- [x] `ir.actions.report` (`qweb-html`, `qweb-pdf`, `qweb-pdf-<engine>`, `print_report_name`, `attachment`/`attachment_use`, groups, Odoo 20's `domain`) and `report.paperformat` with Odoo's formats; the Print menu of forms and lists; reports of more than 20 records printed by a job.
- [x] A swappable `PdfEngine`, Odoo 20's way, and Paper Muncher, Odoo 20's own engine, as a sandboxed process per document (Chromium over the DevTools protocol came first and was dropped: a separate browser service does not fit one binary and PostgreSQL).
- [x] `web`: `web.external_layout` with Odoo 19's Light, Boxed, Bold and Striped designs, the company's fonts, colors and background; Configure Document Layout with a live preview in General Settings ▸ Companies.
- [x] Email templates rendered with QWeb (body) and inline templates (subject, recipients) through `TemplateMailer::renderer()`.
- [x] Settings ▸ Technical ▸ Actions ▸ Reports and Reporting ▸ Paper Format, in Spanish from Odoo 19's wording.

Left for later: `qweb-text` reports, Edit Layout and Preview Document, logo colors in the wizard, Odoo 20's layouts and table designs.

