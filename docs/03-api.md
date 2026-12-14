# 03 · API v1

JSON over HTTP, served by `crisol serve` (crate `crisol-server`), one database per server process. Endpoints need a session: the cookie `crisol_session` (HttpOnly, SameSite=Lax) that login sets, or an API key (`Authorization: Bearer`, below). The exceptions are login, the OpenAPI document, the signup and reset routes of `auth_signup`, the second factor routes (a pending session) and public or token-shared attachments, each described where it appears.

Every answer of `/api/v1` carries `Server-Timing: app;dur=12.3, sql;desc="7 statements"`: how long the server took and how many SQL statements the request ran, shown by the browser's developer tools under the request's timing.

## Errors

Any failure answers with a status code and:

```json
{ "error": { "code": "access_denied", "message": "You may not write res.partner" } }
```

| Status | `code` |
|---|---|
| 400 | `bad_request` (malformed JSON, invalid domain, order or grouping) |
| 401 | `not_authenticated` |
| 403 | `access_denied`, `cross_site_request` |
| 404 | `not_found` (unknown model, method, view or record) |
| 413 | `payload_too_large` (an uploaded file above the server's limit) |
| 422 | `validation` (required field, bad selection, computed field written, a constraint of the model) |
| 429 | `too_many_requests` (sign-in limits) |
| 500 | `internal`: the message never carries internals (addresses, paths, definitions); the details go to the server log |

Constraint messages that modules declare as code terms come in the user's language (`docs/07-translations.md`): `'new' está reservado y no se puede usar como ruta.` for a user in `es_PE`.

## Session

`POST /api/v1/session/login` with `{ "login": "admin", "password": "..." }` → 200 + cookie, body = session info (below). Wrong credentials → 401. Wrong passwords are limited (`AttemptLimiter`, one limiter in the server's memory for every sign-in path): ten for one login or fifty from one address in 15 minutes lock further attempts with 429 `too_many_requests` until the oldest leaves the window, and the right password clears the login's count; reset links take three per login and ten per address an hour, and the second factor (`/session/mfa`, `/session/mfa/resend`) thirty requests per address in 15 minutes. Password hashes (Argon2id) run on the blocking pool, two per core at a time.

The session cookie (`crisol_session`, like the trusted browser's `td_id`) is `HttpOnly`, `SameSite=Lax` and `Secure`: `crisol serve` expects HTTPS in front of it, and only `--insecure-cookie` (what `make serve` passes for local development) drops `Secure`. Every answer carries `Content-Security-Policy` (the web client's own scripts, inline styles, `data:`/`blob:` images, `frame-ancestors 'none'`), `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: same-origin` and `Permissions-Policy`, plus `Strict-Transport-Security` without `--insecure-cookie` (`SecurityHeaders`); files and reports keep their own sandbox policy.

Requests that change something (every method but `GET`, `HEAD` and `OPTIONS`) must come from the web client's origin (`CrossSiteGuard`): a `Sec-Fetch-Site` of `cross-site` or `same-site`, or without it an `Origin` naming another host than `Host` (or `X-Forwarded-Host`), answers 403 `cross_site_request`. Programs, which send neither header, are not affected.

The client's address (devices, login logs, attempt limits, the second factor's email) and the host and scheme of `web.base.url` come from `X-Forwarded-For`, `X-Forwarded-Host` and `X-Forwarded-Proto` only when the connection comes from a trusted reverse proxy (`--trusted-proxies`, `CRISOL_TRUSTED_PROXIES`: addresses or CIDR networks, loopback by default); `X-Forwarded-For` then gives the rightmost address that is not a trusted proxy. From any other peer those headers and `X-Real-IP` are dropped and the peer's address is the client's (`ForwardedHeaders`). In production, also set `web.base.url.freeze`.

When an installed module asks for a second factor (`auth_totp`, `docs/12-phone-sms-and-sign-in.md`) and the browser is not a trusted one (its `td_id` cookie), login answers `200` with `{ "mfa": "totp" }` (or `"totp_mail"`, with `"error"` when the code could not be sent) and a pending session cookie instead: that session opens nothing (every other endpoint answers 401) and expires after 15 minutes. Then:

- `POST /api/v1/session/mfa` `{ "code": "123456", "remember": true }` → 200 + session info: the session opens (and the login is logged); with `remember`, a `td_id` cookie trusts the browser for `auth_totp.trusted_device_age` days. A wrong code → 422 with the reason; the session stays pending. Without a pending session → 401.
- `POST /api/v1/session/mfa/resend` → 204: sends the code again (by email for `totp_mail`); 422 with the reason when it cannot (the hourly limit, the mail server).

The login asks the second factor provider a module registers (`SecondFactors::register`, a `SecondFactorProvider`: whether a second factor is due for this browser's cookies, and to prepare it), so without such a module login is one step; `auth_totp` registers `TotpSecondFactor`. The two endpoints above are routes of the modules (`auth_totp`'s `SecondFactorRoute`, `auth_totp_mail`'s `SecondFactorResendRoute`, see "Module routes" below): 404 without them.

`POST /api/v1/session/logout` → 204, cookie cleared.

Each login is written to `res.users.log` and the user's `login_date`, and registers a device (`res.device`, with its `res.device.log`): platform, browser, computer or mobile, and the address a reverse proxy forwards (`X-Forwarded-For`, else `X-Real-IP`). Requests refresh it at most once an hour, or when the address changes. Calling `revoke` on a device (`/api/v1/models/res.device/call/revoke`, the user's own devices, every one for administrators) deletes its session.

Programs log in with an API key instead of the cookie: `Authorization: Bearer <key>`. Keys are only made in an interactive session, through the identity check and the key duration of the user's groups (My Preferences ▸ Add API Key, below); there is no API to generate one, so a stolen session or key cannot mint keys that outlive it. A key is shown only once, the database keeps its SHA-256. A key works until its `expiration_date` (none: never expires) when its `scope` is empty or `rpc`; deleting the `res.users.apikeys` record revokes it.

Users create their keys, from My Preferences (`res.users.action_get`, the `base.view_users_form_simple_modif` form in a dialog) ▸ Security ▸ Add API Key (`api_key_wizard`). Sensitive actions go through the identity check (`IdentityCheck`): unless the password was confirmed in this session in the last ten minutes (`auth.session.identity_checked_at`), they answer the `res.users.identitycheck` dialog, whose Confirm Password (`run_check`, the password sent in the button's context and never stored) checks it and runs the action. API keys (Bearer requests) have no session and are refused. Then `res.users.apikeys.description` asks for a description and a duration (`selection_duration`: 1 day to 1 year, persistent and custom date for administrators, other users up to the longest `api_key_duration` of their groups, one day by default), Generate key (`make_key`) creates the key and answers `res.users.apikeys.show` with the key in its context (`default_key`): the dialog shows it once with a copy button and nothing stores it. The keys list on the same tab deletes a key with its trash button (`remove`, identity checked). Change password on the same tab (`preference_change_password`, identity checked) opens `change.password.own`, whose Change Password (`change_password`) takes the new password and its confirmation from the button's context, sets it, ends every other session of the user (as any password change or reset does, `Authenticator::set_password`) and reloads; the devices are cards whose Log out (`revoke`) ends their sessions, and Log out from all devices (`action_revoke_all_devices`, identity checked) ends every session of the user but the current one and reloads. Contacts have a `barcode`, unique across contacts, and `additional_identifiers`, a JSON of identifiers by type: `res.partner.additional_identifier_types` answers the types (`GLN`, `DUNS`, `LEI` and `OTHER`, with their label and an example), and a create or write refuses a value whose format or check digit is wrong (GS1 for GLN, nine digits for DUNS, ISO 7064 for LEI). The types of each country come with its localization. A request works in the companies of the `X-Crisol-Companies` header (`3,1`: the current company first), among those the user may work in; unknown ones are ignored and without it the request uses all of them. `GET /api/v1/session` answers `companies` (every allowed company with its `parent_id`, for the switcher's tree) and `active_company_ids`. Users are not restricted by company, so a user still sees their own record and colleagues while working in a branch. Branches are companies with a `parent_id`: `BranchSharedData` keeps their tax ID, company registry, currency and document layout equal to those of their root company, on create and whenever the root or the branch changes, so the form shows them read-only on a branch. Contact managers (`base.group_partner_manager`) merge duplicates from the contacts' Actions menu: Merge Contacts (`base.action_partner_merge`) opens `base.partner.merge.automatic.wizard` with the selected contacts, a radio for the destination and how many records point at each (`partner_reference_counts`); `action_merge` (`PartnerMerge`) moves every many2one, many2many and record reference to the destination, one source at a time, dropping the rows a unique constraint would refuse twice (a follower already following), fills the fields the destination lacks from the others and archives them. A contact with a user cannot be merged away, nor one into its own child contact. User administrators (`base.group_erp_manager`) change other users' passwords from the users' Actions menu: Change Password (`base.action_change_password_wizard`, bound to `res.users`, its context `{"active_ids_field": "user_ids"}` filling the wizard with the selected users) opens `change.password.wizard`, which lists each user with a password box; its Change Password (`change_password_button`, identity checked) sets the passwords written, leaves the blank ones, closes those users' sessions and refuses a change with no password at all. Beside the language, administrators (`base.group_system`) get the Add a language button, which opens the `add-languages` wizard (`base.action_view_base_language_install`).

The same form's Theme (`color_scheme`, module `web`) is System, Light or Dark: `res.users.color_scheme` is related to the user's `res.users.settings` record, which every user gets with their account. The web client reads it from the user's record after the session opens and follows `prefers-color-scheme` while it is System.

Administrators logging in save the address they reached the server at as `web.base.url` (through `X-Forwarded-Host` and `X-Forwarded-Proto`), unless `web.base.url.freeze` is set: links in emails use it.

### Company brand (`web`)

`GET /api/v1/web/company_brand` (`CompanyBrandRoute`), without a session: `{ "name", "logo" }` of the main company (`base.main_company`), the logo as a data URI of its 180 px copy (`logo_web`) or `null` without one. The sign-in pages show it; it answers nothing else of the company.

### Signup links (`auth_signup`)

Routes of `auth_signup` (`SignupInfoRoute`, `SignupRoute`, `PasswordResetRoute`), without a session; 404 when the module is not installed (`docs/11-messaging.md`):

- `GET /api/v1/auth/signup?token=…` → `{ "token", "name", "login" }` of a valid invitation or reset link, 404 for an invalid, expired or spent one.
- `POST /api/v1/auth/signup` `{ "token", "password" }`: sets the password (ending every session the user had), spends the link and answers like `POST /api/v1/session/login`: the session (cookie and session body), or `{ "mfa": "<kind>" }` with a pending session when the user has a second factor, which `POST /api/v1/session/mfa` completes. A link never skips the second factor.
- `POST /api/v1/auth/reset_password` `{ "login" }` → 204: emails a reset link to the user of that login or email, if there is one. The answer is the same, and as fast, whether the account exists, has an email or the email could be sent: the link is sent after answering and failures only reach the server log. Likewise an unknown login costs the same password hash as a known one.

`GET /api/v1/session` → session info:

```json
{
  "user": { "id": 2, "name": "Administrator", "login": "admin", "lang": "es_PE" },
  "company": { "id": 1, "name": "My Company" },
  "companies": [{ "id": 1, "name": "My Company" }],
  "groups": ["base.group_user", "base.group_system"],
  "lang_parameters": { "date_format": "%d/%m/%Y", "time_format": "%H:%M:%S" },
  "modules": ["base", "web", "mail"],
  "metadata_version": "4a58cf6b…"
}
```

The server writes `user`, `groups` and `modules`; the other keys come from the session info providers modules register (`SessionInfoProviders::register`): base adds `company`, `companies` and `lang_parameters`. `lang_parameters` are the strftime formats of the user's language (`res.lang`), which the web client formats dates and times with. `modules` are the installed modules in load order: the web client turns on the addons of those it has one for (`mail`'s chatter, inbox and activity menu) instead of probing for them.

`metadata_version` (base, `MetadataVersion`) is a hash of what the fields, views, menus and favorites a user sees depend on: the metadata generation (`crisol.metadata.state`, raised by every write to views, fields, selections, models, languages, menus, window and URL actions and favorites, `MetadataGeneration`), the permission generation, the user, language, company, groups and installed modules. The web client keeps those answers in IndexedDB under it (`MetadataCache`), so after a reload it asks only for records; a changed version drops what was kept.


### Module routes

A module adds HTTP endpoints under `/api/v1` with `Routes::register(registry, ..)` and a type implementing `ModuleRoute` (both in `crisol-hooks`), kept in its `src/routes/` folder: a method, an exact path, a summary for `GET /api/openapi.json`, who may call it (`RouteAccess::Public`; `PendingSession` for a session waiting for its second factor, whose calls count against the address's second factor attempts; or `User` for a signed-in user or an API key, whose route runs in the user's environment with their permissions, inside the request's transaction, and gets in `RouteRequest::group_ids` the groups that count for the interface, Technical Features only in developer mode) and its attempt limits (`RouteAttemptLimit`, per address or per a text of the body). The server reaches them through the API's fallback, so a module installed while it runs answers at once, and keeps what every route shares: the limits, one transaction (as the superuser for public and pending-session routes), and the sessions and cookies. Its `contract()` (`RouteContract`) describes it for the OpenAPI document: the JSON schema of the body it reads (of the query for a `GET`), what it answers (`RouteAnswer::Json(schema)`, `NoContent`, `Session`, or `File` with the schema of its 202 when a job may make it) and the refusals it gives (404, 422). A path may hold parameters (`/reports/jobs/{id}`, read with `RouteRequest::path_integer`; the contract gives their schema with `with_path_parameter`). A route answers `RouteResponse`: JSON, `Accepted` (202 with JSON, a job that will make the answer), a `File` (`RouteFile`: the bytes, their type and name, inline or as a download, with `Cache-Control: no-store` and the sandboxing policy of files), 204, 400 (`BadRequest`), 404, a refusal (422, the transaction still commits), `SignIn { user_id }` (the server asks for the second factor or opens the session) or `SessionCompleted { cookies }` (the pending session opens, with the route's cookies set `HttpOnly`, `SameSite=Lax`, `Secure` behind HTTPS). A route that `runs_after_answer` gets 204 at once and runs afterwards, its failures going to the log.

## Navigation

`GET /api/v1/navigation` (base's `NavigationRoute`) → the window actions the user may open and the menu tree that leads to them, in one answer, with menu and action names in the user's language (translatable fields):

```json
{
  "actions": [
    { "id": 5, "xml_id": "base.action_partners", "path": "contacts", "name": "Contacts", "model": "res.partner",
      "view_modes": ["kanban", "list", "form"], "domain": [], "context": {},
      "target": "current", "binding_model": false, "help": "Create a Contact in your address book." }
  ],
  "menus": [
    { "id": 1, "name": "Contacts", "sequence": 10, "icon": "users", "color": "#0d7680", "action_id": null, "children": [
        { "id": 2, "name": "Contacts", "sequence": 10, "icon": null, "color": null, "action_id": 5, "children": [] }
    ]}
  ]
}
```

`actions` holds every window action whose model the user may read, in a menu or not, ordered by id; the web client resolves the paths of its URLs with it. Each menu names its action by `action_id`, one of `actions`, or `null` for a menu that only groups others. Root menus are the apps of the home screen and carry `icon` (a Lucide icon name, e.g. `users`) and `color` (hex); children have both `null`.

A menu shows when it has no `group_ids` or the user has one of them, and its action's model is readable; a menu without action shows when one of its children does. Technical Features (`base.group_no_one`) only counts in developer mode: every internal user has the group through Internal User, and a request carrying `X-Crisol-Debug: 1` (the web client sends it on every request while developer mode is on) lets it count. The same holds for `groups="..."` on view elements (`GET /views/{type}`). Portal and public users lack the group, so the header changes nothing for them.

Fields of an action:

- `path` is the readable segment of the web client URL (`/crisol/contacts`), the `ir.actions.act_window.path`. Every window action has one: it is required and unique, matches `[a-z][a-z0-9_-]*`, may not be `new` and may not start with `m-` or `action-`. The shipped ones follow the names: `contacts`, `companies`, `users`, `groups`, `privileges`, `access-rights`, `restrictions`, `field-access`, `access-explain`, `currencies`, `currency-rates`, `countries`, `country-states`, `country-groups`, `languages`, `add-languages`, `sequences`, `apps`, `user-device`, `settings`, `api-keys`, `crons`, `email-templates`; the others are readable names: `contact-tags`, `industries`, `banks`, `bank-accounts`, `menu-items`, `window-actions`, `views`, `user-filters`, `models`, `fields`, `fields-selection`, `external-identifiers`, `system-parameters`, `user-defined-defaults`, `cron-triggers`, `jobs`, `mail-servers`, `emails`, `messages`, `message-subtypes`, `tracking-values`, `notifications`, `followers`, `activity-overview`, `activity-types`, `sms`, `sms-templates`, `send-sms`.
- An action whose `view_modes` is only `form` is a settings action: the web client draws the settings form of its model (`docs/09-settings.md`).
- `xml_id` is the action's external identifier (`module.name`), `false` for actions created through the API.
- `help` is what the view shows while it has no records, `false` without one; its first paragraph is the title.
- `target` is `new` for actions that open in a dialog (wizards), `current` otherwise. `binding_model` is the technical name of the model whose form gear lists the action, `false` for none.

## Model metadata

`GET /api/v1/models/{model}/fields` → every field the user may read (sensitive fields are never listed), with `string`, `help` and option labels read from `ir.model.fields` and `ir.model.fields.selection` in the user's language (the options of a selection taken from a method are the ones it answers); computed fields carry `depends` and `store`, and fields an onchange method watches `"onchange": true` (`docs/06-orm-reference.md`):

```json
{
  "name":       { "type": "char", "string": "Name", "help": "...", "required": true, "readonly": false },
  "state":      { "type": "selection", "string": "Status", "selection": [["draft", "Quotation"], ["sale", "Sales order"]], ... },
  "complete_name": { "type": "char", "string": "Complete Name", "depends": ["name", "parent_id"], "store": true, ... },
  "partner_id": { "type": "many2one", "string": "Customer", "relation": "res.partner", ... },
  "order_line": { "type": "one2many", "string": "Lines", "relation": "sale.order.line", "relation_field": "order_id", ... }
}
```

`GET /api/v1/models/{model}/views/{type}` with `type` in `list`, `form`, `kanban`, `search` → the primary view of that type (lowest priority, no `inherit_id`) with every extension applied, each view translated term by term into the user's language, as a JSON tree:

```json
{ "xml_id": "base.view_partner_form", "arch": { "tag": "form", "attrs": { "string": "Contact" }, "children": [ { "tag": "field", "attrs": { "name": "name" }, "children": [] } ] } }
```

In form views, the zip, city and state fields of each address block (`<div class="o_address_format">`) are ordered as the address format of the current company's country writes its city line: `%(city)s %(state_code)s %(zip)s` gives city, state, zip; `%(zip)s %(city)s` gives zip, city, then state.

In contact and company forms, `<field name="vat">` and `<label for="vat">` take the `vat_label` of the current company's country as their `string` (RUC in Peru).

`?view=<external identifier>` asks for the view an action names instead of the primary one; it must be a full external identifier (`module.name`) of a primary view of that model and type, otherwise 404.

Text nodes appear as `{ "text": "..." }`. `<button type="action" name="%(module.xml_id)d">` is served with the window action's id as `name` resolves it; a button naming an action that does not exist is left out. Attributes `invisible`, `readonly`, `required`, `column_invisible` and the decorations (`decoration-muted`: a list row the expression holds for reads muted) hold a compiled expression as a JSON string:

- `{"field":"is_company"}` — value of a field of the record
- `{"value":false}` — literal (string, number, boolean, null)
- `{"list":["draft","sent"]}` — list literal
- `{"op":"not","operand":E}`
- `{"op":"and"|"or","left":E,"right":E}`
- `{"op":"=="|"!="|"<"|"<="|">"|">="|"in"|"not in","left":E,"right":E}`

The `context` of a button or a field is compiled when it is a dict, `{"dict": {"password": {"field": "password"}}}`, and dropped otherwise; the web client sends a button's evaluated value as the arguments of the method, and gives the `default_<field>` values of a one2many's to the lines it adds.

Truthiness follows Python: `false`, `null`, `0`, `""` and `[]` are false. A many2one value counts by its id. When there is no view of a type, a default one is generated from the fields (`name` first).

## Records

All record endpoints are `POST` with a JSON body.

`/api/v1/models/{model}/search_read`

```json
{ "domain": [["name", "ilike", "acme"]], "fields": ["name", "partner_id"], "order": "name", "limit": 80, "offset": 0 }
```
→ `{ "records": [ { "id": 7, "name": "Acme", "partner_id": [3, "Beta"] } ], "total": 1, "total_limited": false }`

`"count_limit": 10000` counts the total up to that many records only: counting every match of a large table costs as much as reading it. When more records match, `total` is the limit and `total_limited` is `true`; the web client's lists send it and show `1-80 / 10000+`.

Archived records (`active` false) are left out unless the domain mentions `active`. `"context": { "active_test": false }` finds them too; `read_group` and `name_search` take the same `context`.

Value encoding in responses: empty values are `false`; many2one is `[id, "display name"]`; one2many and many2many are id lists; monetary is a decimal string (`"590.00"`); date `"2026-12-05"`; datetime RFC 3339 UTC.

`/api/v1/models/{model}/read` `{ "ids": [7], "fields": [] }` → `{ "records": [...] }` (empty `fields` = every readable field).

`/api/v1/models/{model}/create` `{ "values": { "name": "Acme" } }` → `{ "id": 8 }`; with `"fields": ["name", "country_id"]` it also answers `"record"`, the created record read in the same transaction, which saves the client a read. A new `res.config.settings` starts from the current settings (`CurrentSettingsDefaults`, the values of `default_get`), so `{ "values": {}, "fields": [...] }` opens the settings in one request.

`/api/v1/models/{model}/write` `{ "ids": [8], "values": { "city": "Lima" } }` → `{ "ok": true }`

`/api/v1/models/{model}/unlink` `{ "ids": [8] }` → `{ "ok": true }`

`/api/v1/models/{model}/copy` `{ "ids": [8, 9], "default": { "city": "Cusco" } }` → `{ "ids": [12, 13] }`: one copy per record, in order, with the copied fields of each and then `default` (`RecordSet::copy`, `docs/06-orm-reference.md`); it needs the read and create operations.

`/api/v1/models/{model}/onchange` `{ "values": { "name": "Ann", "is_company": false, "company_type": "company" }, "field": "company_type" }` → `{ "values": { "is_company": true } }`: what changes in a form when one field changes, nothing written. `values` are the form's values in request encoding; only the fields whose value changes come back, in response encoding. Without `field`, the values are those of a new record: the answer adds the defaults of the fields it lacks and every computed field it lacks. The web client calls it when it opens a new record (with the `default_<field>` values of the action's context) and when the user changes a field another field depends on, a computed field with an inverse or a field an onchange method watches.

Value encoding in requests: computed fields are written only when they have an inverse or are declared writable; `false` clears a field; many2one takes an id; many2many takes the full list of ids; monetary accepts a number or a decimal string.

Binary and image fields read as the SHA-256 checksum of their content (64 hex digits) or `false`. They are written with a checksum returned by `POST /api/v1/content` (below) or with base64 content; an image is checked and scaled, and its resized copies (`image_128`…) follow (`docs/06-orm-reference.md`).

`/api/v1/models/{model}/name_search` `{ "query": "ac", "limit": 8 }` → `{ "results": [[7, "Acme"]] }` (for many2one inputs).

`/api/v1/models/{model}/call/{method}` `{ "ids": [7], "arguments": {} }` → `{ "result": ... }`. Only methods exposed with `#[api(read)]` or `#[api(write)]`; form buttons `<button name="archive" type="object"/>` use it. After a write method commits, the server installs and uninstalls the modules it marked (`to install`, `to remove`, as `res.config.settings.execute` does) and the next requests see the new modules (`docs/09-settings.md`). The settings form uses `res.config.settings`'s `default_get`, `execute` and `module_changes`.

### Messaging (`mail`)

The chatter, the inbox and the activity menu are model methods called through `/call/{method}`: `mail_thread_data`, `message_post`, `message_subscribe`, `message_unsubscribe` and `mail_follower_subtypes` on any model inheriting `mail.thread` (`/api/v1/models/res.partner/call/message_post` `{ "ids": [5], "arguments": { "body": "<p>Hi</p>", "subtype_xmlid": "mail.mt_comment", "partner_ids": [7] } }`), `action_done`, `action_feedback` and `systray_activity_groups` on `mail.activity`, `inbox_data` and `mark_as_read` on `mail.notification`, `send_mail` on `mail.template`, `test_smtp_connection` on `ir.mail_server`. They are described in `docs/11-messaging.md`. A method may answer the `{"type": "ir.actions.client", "tag": "display_notification", "params": {"message", "type"}}`, which the web client shows as a toast. It may also answer `{"type": "ir.actions.act_url", "url", "target"}` (`ActionResponse::Url`): the client opens the link in a new tab (`new`), in place of the page (`self`) or downloads it (`download`), and only follows `http`, `https` or paths of the server. `ir.actions.act_url` records keep such links as data.

### SMS (`sms`)

`action_send_sms` on any model inheriting `mail.thread` (`{"number_field_name": "phone"}`) answers the Send SMS dialog (`sms.composer`) for the record; the composer's `action_send_sms` queues the SMS and answers a `display_notification`. `sms.sms` has `send`, `action_set_outgoing` and `action_set_canceled` (Send Now, Retry, Cancel). Described in `docs/12-phone-sms-and-sign-in.md`.

## Grouping

`/api/v1/models/{model}/read_group`

```json
{ "domain": [], "groupby": "country_id", "aggregates": ["amount_total"] }
```
→
```json
{
  "groups": [
    { "value": [1, "Peru"], "label": "Peru", "count": 4, "aggregates": { "amount_total": "4250" },
      "domain": [["country_id", "=", 1]] },
    { "value": false, "label": "None", "count": 2, "aggregates": { "amount_total": "0" }, "domain": [["country_id", "=", false]] }
  ],
  "totals": { "count": 6, "aggregates": { "amount_total": "4250" } }
}
```

`groupby` accepts char, selection, boolean, many2one (value `[id, "name"]`) and date fields (`"date_order:month"`, value `"2026-12"`; `day`, `month` or `year`, `month` when none is given). `aggregates` lists integer, float and monetary fields; they are summed, and monetary sums and totals are decimal strings, never rounded. Each group's `domain` lists its records when combined with the request domain. Groups are ordered by label, empty values last.

`/api/v1/models/{model}/read_group_combinations` groups by several fields at once, for pivot tables and charts:

```json
{ "domain": [], "groupby": ["country_id", "date_order:year"], "aggregates": ["amount_total"] }
```
→
```json
{
  "groups": [
    { "values": [[1, "Peru"], "2026"], "labels": ["Peru", "2026"], "count": 4, "aggregates": { "amount_total": "4250" },
      "domain": [["country_id", "=", 1], ["date_order", ">=", "2026-01-01"], ["date_order", "<", "2027-01-01"]] }
  ]
}
```

One group per combination of values that has records, ordered field by field; an empty `groupby` answers the totals as one group with no values. Fields, aggregates and domains follow `read_group`.

## Search views

Besides `<field>`, the search arch may contain predefined filters and groupings, rendered in the search menu:

```xml
<search>
    <field name="name"/>
    <filter name="companies" string="Companies" domain='[["is_company", "=", true]]'/>
    <filter name="people" string="People" domain='[["is_company", "=", false]]'/>
    <separator/>
    <filter name="archived" string="Archived" domain='[["active", "=", false]]'/>
    <group>
        <filter name="group_city" string="City" group_by="city"/>
        <filter name="group_country" string="Country" group_by="country_id"/>
    </group>
</search>
```

`domain` is JSON (not Python). Filters between two separators are OR-combined, groups of filters are AND-combined. `group_by` filters live in `<group>`.

## Files and images

Contents live in the attachment store; `ir.attachment` rows link them to records (`res_model`, `res_id`) and, for binary and image fields, to the field (`res_field`). Every served file answers `ETag` (its checksum) and `304 Not Modified` to a matching `If-None-Match`; with any `unique` query value (a checksum, a `write_date`) it is cached for a year (`Cache-Control: private, max-age=31536000, immutable`), otherwise revalidated (`private, no-cache`). Files carry `Content-Disposition` (`inline`, or `attachment` with `?download=true` and always for HTML, SVG, XML and scripts) with the UTF-8 name in `filename*`, `X-Content-Type-Options: nosniff` and a sandboxing `Content-Security-Policy`. Uploads are `multipart/form-data` and refused with 413 above `crisol serve --max-upload-size` (128 MiB by default). MIME types are detected from the content, never taken from the client.

`POST /api/v1/attachments` — parts `file` (one or more), optional `res_model` and `res_id` (together; the user must be able to write that record) and `description`. Creates one attachment per file; what a module adds to an upload comes from the `AttachmentExtension` it registers (`AttachmentExtensions::register`) (base: the record's company and the `description`); HTML, SVG and other active contents uploaded by non-administrators are stored as `text/plain`:

```json
{ "attachments": [ { "id": 12, "name": "contract.pdf", "mimetype": "application/pdf", "file_size": 48213,
                     "checksum": "9f86d0…", "res_model": "res.partner", "res_id": 5, "type": "binary" } ] }
```

`GET /api/v1/attachments/{id}/content[?download=true]` — the content of an attachment the user may read; a public attachment, or one requested with its `access_token`, is served without a session (`AttachmentExtension::shared`: base compares the attachment's token in constant time). An attachment that does not exist and one the user may not read answer the same 404 (401 without a session). A link attachment (`type = url`) redirects to its URL, only within a session (401 without one, public or not), so the server never sends strangers to another site.

`POST /api/v1/content` — exactly one `file` part, stored without a record: `{ "checksum": "…", "name": "logo.png", "mimetype": "image/png", "file_size": 6197 }`. The web client writes the checksum on a binary or image field with the record; contents never referenced are removed by `crisol attachment-gc`.

`GET /api/v1/content/{model}/{id}/{field}[?download=true&filename_field=name]` — the content of a binary or image field of a record (model read access and company rule); `filename_field` names the char field holding its file name.

`GET /api/v1/image/{model}/{id}/{field}[/{size}]` — an image field, the `/web/image`. `size` is 128, 256, 512, 1024 or 1920: the copy of that size is served (`image_1920/128` serves `image_128`), or the image is scaled on the fly when the model keeps none. A record without image gets a generated SVG avatar: its initial on a colour derived from its name and creation date.

```
/api/v1/image/res.partner/5/image_1920/128?unique=9f86d0…
/api/v1/image/res.users/2/image_128
```

## Reports

The Print menu and its files (`docs/13-reports.md`):

The Print menu and printing are routes of base (`ReportsRoute`, `ReportPrintRoute`, `PrintJobRoute`, `PrintJobContentRoute`):

- `GET /api/v1/reports?model=res.partner&ids=5` → the reports bound to the model (`binding_model_id`) that the user may print: none without `print` on the model, only those of the user's groups when the report has some, and only those whose `domain` the records match: `[{ "id": 3, "xml_id": "sale.action_report_saleorder", "name": "Quotation / Order", "report_name": "sale.report_saleorder", "report_type": "qweb-pdf", "multi": false }]`.
- `POST /api/v1/reports/print` `{ "report": "base.report_partner", "converter": "pdf", "ids": [5, 6], "download": false }` — prints the records with the report (its external identifier or its `report_name`; `converter` is `pdf` or `html`): the file, `inline` unless `download`, named after the report's `print_report_name`, with `Cache-Control: no-store` and the sandboxing policy of files. More than 20 records as PDF answer `202 { "job_id": 41 }`: a job prints them. Without a PDF engine (`crisol serve --pdf-engine none`, or no `paper-muncher` program), PDFs answer `422`.
- `GET /api/v1/reports/jobs/{id}` → `{ "state": "done", "error": false, "ready": true }` and `GET /api/v1/reports/jobs/{id}/content` → the file, only to the user the job prints for.

## Access

Permissions are `crisol.grant` records (`docs/08-permissions.md`) enforced by the ORM on every endpoint, plus the multi-company rule. Refusals answer `403 access_denied`. Fields hidden to the user are left out of `fields`, views, reads and exports; read-only ones come with `"readonly": true`. Values of `sensitive` and `secret` fields are never sent back nor tracked in the chatter.

`/api/v1/models/{model}/export` `{ "ids": [7], "fields": ["name"] }` → `{ "records": [...] }`, needs `export` on every record.

`/api/v1/models/{model}/import` `{ "rows": [{ "name": "Acme" }] }` → `{ "ids": [8] }`, needs `import` and `create`.

## Permissions

- `GET /api/v1/permissions/operations/{model}` → `[{ "name": "read", "method": false, "description": false }, { "name": "confirm", "method": "action_confirm", "description": "Confirm the quotation" }]`.
- `POST /api/v1/permissions/explain` `{ "user_id": 5, "model": "res.partner", "operation": "write", "record_id": 7 }` → `{ "decision": "allowed", "reason": "granted", "deciding_grant_ids": [56], "grants": [...], "fields": [["vat", "hidden"]] }`.
- `POST /api/v1/permissions/simulate` `{ "user_id": 5, "models": [] }` → `{ "user_id": 5, "models": [{ "model": "res.partner", "operations": ["read", "write"], "limited": ["write"], "fields": [["vat", "hidden"]] }] }`.
- `GET /api/v1/permissions/grants/{id}/review` → `{ "condition": "...", "uses_index": true, "total_cost": 8.27, "scans": [["Index Scan", "res_partner"]] }`.
- `GET /api/v1/permissions/privileges` (base's `PrivilegesRoute`) → `{ "categories": [{ "id": 1, "name": "User types", "privileges": [{ "id": 1, "name": "User type", "groups": [...] }] }], "other_groups": [...] }`.

Explain, simulate and review need read access to `crisol.grant`. Those users may also send `X-Crisol-Simulate-User: <user id>` with any request to see the answer of another user whose groups they all have (403 otherwise); such requests are always rolled back, and method calls that change data (`#[api(write)]`, which may send mail or reach other services) answer 403.

Attachments follow the `ir.attachment` access, added by the permission engine to every rule of `ir.attachment` (`AttachmentRule`, `docs/08-permissions.md`) and so enforced by the ORM on every endpoint: a public attachment is readable by anyone; an attachment of a record follows the user's rule on that record, `read` to read it and `write` for any change; an attachment of no record belongs to its creator and administrators. `checksum`, `file_size`, `mimetype`, `res_field` and `access_token` are read-only for everyone (`crisol.field.access`): the server sets them.

## Real time

`GET /api/v1/websocket` upgrades to a WebSocket for a signed-in session (same-site only). The client sends `{"event": "subscribe", "channels": ["record:res.partner:12"], "last": 42}`; the server answers `{"type": "bus/subscribed", "channels": [...]}` with the channels it accepted (always the user's own `res.users:<id>` and `res.partner:<id>`, plus the record channels the user can read), first sends the notifications of those channels after `last`, and then each new one as `{"id", "channel", "type", "payload"}`.

## OpenAPI

`GET /api/openapi.json` (OpenAPI 3.1, no session needed) describes every endpoint above and every route of the installed modules: the request body or query of each, its answers with their JSON schemas (`components.schemas`: `SearchReadRequest`, `SessionInfo`, `Error`…), the error answers it may give, the two ways in (`securitySchemes`: the `crisol_session` cookie and the `Bearer` API key) and the `X-Crisol-Simulate-User` and `X-Crisol-Debug` headers; path parameters naming a model list the installed models. It is built by `OpenApiDocument::of(registry)`, and `crates/crisol-cli/tests/integration/openapi_coverage_test.rs` checks it against the server's router and the routes of every module of the binary.

## Snapshots of the answers

`crates/crisol-server/tests/integration/api_snapshot_test.rs` freezes what the web client reads: the session and its login (with and without a second factor), the navigation (administrator, internal user, developer mode), views and fields, records (`create`, `search_read`, `read`, `write`, `unlink`, `name_search`, `onchange`, `read_group`, a refused write), permissions (operations, explain, simulate, privileges), the Print menu and printing, attachments and the `web/company_brand` module route. Each answer is a file under `snapshots/<endpoint>/<case>.json` with the request, the status and the body; date-times are masked (`<datetime>`), ids are kept, as each test's database is cloned from the same template. A changed answer fails the test with the first JSON pointer that differs. To change the API on purpose, run `make snapshots`, which rewrites the files, review the diff of the endpoint you meant to change only, and say why in the commit.
