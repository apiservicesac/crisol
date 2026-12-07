# Crisol web client

Angular 22 single-page client for the Crisol server. It talks only to the JSON API described in `docs/03-api.md` and renders every screen from the server's menus, fields and view archs.

Everything runs in Docker through the Makefile at the repository root; nothing is installed on the host.

| Command            | What it does                                                                                                                                     |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `make web-install` | Installs dependencies with pnpm (through corepack, version pinned in `package.json`).                                                            |
| `make web-dev`     | Angular dev server on `WEB_DEV_PORT` (default 5190), proxying `/api` to `CRISOL_SERVER` (default `http://127.0.0.1:8090`, see `proxy.conf.mjs`). |
| `make web-build`   | Production build into `web/dist` (`index.html` at its root), which `make serve` hands to the Rust server.                                        |
| `make web-test`    | Unit tests (Vitest through the Angular CLI).                                                                                                     |
| `make web-format`  | Formats the sources with Prettier.                                                                                                               |
| `make web-check`   | Prettier, ESLint, type check, unit tests and production build, with zero warnings.                                                               |

## Stack

Angular 22 (standalone components, zoneless, signals, new control flow), TypeScript 6.0 strict, TanStack Query for all server state, `@angular/aria` and the CDK for menus, tabs and dialogs, Lucide icons through `@lucide/angular`, Tailwind CSS 4 restricted to the design tokens, Transloco for the UI chrome (Spanish by default, English).

## Layout

```
src/
  styles/        tokens.css (the only colors, type scale, radii and shadows) and utilities.css
  app/
    core/        api (client, errors, endpoint services, response types), session, i18n,
                 expressions (invisible/readonly/required), format, layout, preferences
    design/      presentational components without business logic (button, input, menu, tabs, toast…)
    shell/       app shell, navbar, systray, home launcher, command palette (Ctrl K), menu store
    views/       control panel and search, list, kanban, form (nodes, widgets, statusbar), chatter, settings form
    pages/       one component per route; actionStack renders every /crisol/… URL
```

## URLs

The router works like Odoo 19's, under `/crisol` instead of `/odoo`. The menu is not in the URL: the URL is the breadcrumb stack, one `[active_id/]<path>[/<id>|/new]` group per entry, where `<path>` is the action's `path` (`docs/03-api.md`).

| Screen                                                                     | URL                                                      |
| -------------------------------------------------------------------------- | -------------------------------------------------------- |
| Login                                                                      | `/login`                                                 |
| Home (apps)                                                                | `/crisol` (`/` redirects to it)                          |
| An action's list or kanban                                                 | `/crisol/contacts`                                       |
| A record                                                                   | `/crisol/contacts/5`                                     |
| A new record                                                               | `/crisol/contacts/new`                                   |
| General settings (an app of it)                                            | `/crisol/settings` (`/crisol/settings#general_settings`) |
| A record opened from another record (active id 5)                          | `/crisol/contacts/5/companies/3`                         |
| An action whose active id (6) is not the record before (5)                 | `/crisol/contacts/5/6/companies`                         |
| The attachments of a record (the chatter's paperclip)                      | `/crisol/contacts/5/attachments`                         |
| Every attachment (Settings ▸ Technical ▸ Database Structure ▸ Attachments) | `/crisol/attachments`                                    |
| The inbox (the systray's bell, with `mail`)                                | `/crisol/inbox`                                          |
| My activities (the systray's activity menu), of one model                  | `/crisol/my-activities?model=res.partner`                |
| Set a password from an invitation or reset link, or ask for one            | `/reset-password?token=…`                                |

- `shell/router/crisolUrl.ts` serializes and parses the stack (`ActionStackEntry`: `path`, `activeId`, `resId`). As in Odoo, a number or `new` after a path is that entry's record and a number before a path is its active id; `/crisol/contacts/5` is the stack `contacts` (list) → `contacts` record 5, and the list entry folds into the record's when serialized. Any other segment (`action-…`, `m-…`, model names, ids not next to a path) makes the URL not found.
- `shell/router/actionStack.ts` builds the moves: open a record from a list (`withRecord`), pager and "New" in a form (`withRecordReplaced`), back to the previous breadcrumb (`parent`).
- `shell/router/actionResolver.ts` finds each path among `GET /api/v1/actions`; an unknown path shows the not found page. The app (navbar) is the one whose menus open the deepest action of the stack, as Odoo deduces it from the action.
- An action whose only view mode is `form` (Odoo's settings actions, `settings` among them) shows the settings form of its model; its URL anchor names the app shown.
- Every state lives in the URL, so reload and the browser's back and forward buttons restore any screen.
- An action opened from a record (`ActionStack.withAction`) whose `context` names `active_model_field` and `active_id_field` lists only the records pointing at it: `attachments` under a contact shows `res_model = res.partner` and `res_id = 5`, and its Upload button attaches the files to that contact.

## Conventions

- File names in camelCase, classes in PascalCase without suffixes, selectors `crisol-` + kebab case.
- One component, service or type family per file; templates inline up to about 40 lines, otherwise a sibling `.html`.
- `input()`, `output()`, `model()`, `inject()`, `computed()`; OnPush everywhere; no manual subscriptions in components.
- No component stylesheets: Tailwind classes built only from the tokens. Every visible string goes through Transloco.
- Type assertions live only in `core/api/narrow.ts`, where the server JSON is trusted to match the contract.

## Menus and developer mode

The navbar shows the menus of `GET /api/v1/menus` as the server sends them (`shell/menuStore.ts`): a leaf is a link, a submenu a dropdown with one section per nested submenu, and the Settings app starts with General Settings (its first menu, as in Odoo). The client hides nothing on its own: which menus a user sees is decided by their groups on the server. Developer mode (Settings ▸ General Settings ▸ Developer Tools, kept in this browser by `core/preferences/developerModeStore.ts`) sends `X-Crisol-Debug: 1` with every request, so the menus and view elements of Technical Features (`base.group_no_one`) come back for internal users, as in Odoo 19's debug mode; the menu and view queries key on it, so switching it fetches them again. Without it the Settings navbar reads General Settings and Users & Companies; with it, Translations and Technical are added, and Users & Companies lists Groups and Privileges. Currencies and their rates are in Contacts ▸ Configuration ▸ Localization until Invoicing exists.

An action whose `target` is `new` (a wizard such as Explain Access) opens in a dialog over the screen the user came from (`pages/dialogAction/dialogActionPage.ts`), and the actions bound to a model (`binding_model`) are entries of its form's gear, opened with the record in the field their context's `active_id_field` names. The user form's See as this user answers the `see_as_user` client action: while it is active, every request carries `X-Crisol-Simulate-User` (`core/session/simulationStore.ts`) and a banner offers the way back.

The buttons and statusbar of the arch's `<header>` form the bar at the top of the sheet, as in Odoo; buttons elsewhere in the sheet flow inline. Fields look as in Odoo: no box, a line under them on hover and focus (`design/input`, `design/select` with `inline`), and read-only values as plain text. Form views are metadata driven: the chatter shows only when the arch has Odoo 19's `<chatter/>` after the sheet, as the contact and company forms do. On a model inheriting `mail.thread` it is Odoo's chatter (messages, notes with mentions, followers, activities, `views/chatter/`, `docs/11-messaging.md`), polled every 30 seconds until the real-time bus exists; on any other model it shows the record's history. The edited values are one signal map keyed by field name (`views/form/formState.ts`) and each field type has a widget in `views/form/widgets/widgetRegistry.ts`, checked against the API's field types at compile time; `widget="..."` picks one of `views/form/widgets/namedWidgets.ts` instead (`user_privileges`, `image`, `binary`, `attachment_preview`, `code` (with `options="{'mode': 'xml'}"` a view architecture shows one element per line, indented), `boolean_toggle`, `color_picker`, `timezone_mismatch` (the timezone with a warning when it is not the browser's, and the time it is there), `many2many_tags` (the tags in their colors with `options="{'color_field': 'color'}"`, also in lists and kanban cards, read in one batch per related model by `views/shared/relatedTagsStore.ts`), and `email`, `phone` and `url`, whose icon sends, calls or visits and which ask the server's onchange once the input loses the focus (a phone is formatted when complete), a phone with `options="{'enable_sms': True}"` adding Odoo's SMS button (saves the record and opens Send SMS), and `audit_changes`, the changes of an audit entry field by field with their value before and after). As in Odoo, a many2many without widget is a list of its records (the users of a group) with a remove button per row and Add a line, and `mode="kanban"` shows them as cards; in an edited list row it shows its tags. `options` are read by `archOption`, `digits="[12, 6]"` sets the decimals of a number (`archDigits`), and a list arch's `decoration-muted` mutes the rows it holds for (an inactive currency). In lists and kanban cards a selection reads as text and becomes a badge only with `widget="badge"`, as in Odoo. `binary_size` writes a byte count as a size (`32 bytes`, `1.21 KB`) wherever it shows, and a kanban's `image_mimetype` field is the card's portrait as the icon of the file's type (`design/icon/mimetypeIcon.ts`). In lists, booleans show a read-only checkbox, `boolean_toggle` a switch that saves the record at once and `color_picker` the color's dot (Odoo's twelve tag colors are tokens).

An address block of a group (`<span class="o_td_label">` or `<label>` followed by `<div class="o_address_format">`, as Odoo's contact, company and bank forms) is one row (`views/form/nodes/addressNode.ts`): the label beside the fields, one per line except city, state and zip, which share a line in the order the server gave them after the company's country.

When the user changes a field that a computed field of the form depends on (`depends` in `GET /fields`), or a computed field with an inverse, `FormContext.fieldChanged` asks the server's onchange (`docs/03-api.md`) and the values it answers join the edited ones, so the form shows them at once and saving sends them.

Object buttons (`<button type="object">`) save the record, call the method with their `context` dict as arguments (Odoo's `context="{'password': password}"`, compiled by the server) and follow the action it answers through `views/dialogs/actionRunner.ts`, as Odoo's action service: `reload` reloads the page, a window action with `target: new` opens its form in a dialog (`views/dialogs/formDialog.ts`: the sheet, the `<footer>` buttons, `default_<field>` context values on a new record, the form view the action names in `views`), and any other window action opens above the record in the breadcrumbs. A dialog's object button saves its record, calls the method and closes the dialog with the answer, which is followed in turn (a wizard leading to the next one); `special="cancel"` closes it. Texts between elements (`<p>`, `<h3>`, `<strong>`, `<code>`) render in forms, so wizards keep their sentences.

Files and images go through `core/api/contentApi.ts` (multipart uploads) and `core/api/contentUrls.ts` (URLs of `docs/03-api.md`, "Files and images"). Image and binary widgets store a picked file with `POST /api/v1/content` and keep its checksum as the field value, saved with the record; `class="oe_avatar"` floats the image to the top right of the sheet. An image field in a list arch is the avatar of the first column, `widget="many2one_avatar"` the avatar of the linked record, the first image field of a kanban arch the card's portrait, and the user menu shows the user's `image_128`; images load at 128 px with the checksum as cache key, and `crisol-avatar` falls back to initials. As in Odoo, a model whose arch has no image gets no avatar nor portrait. The chatter's paperclip counts the attachments of a saved record and opens them (`views/chatter/attachmentsButton.ts`).

A list sums a numeric column only when its arch says `sum="..."` (or averages it with `avg="..."`), in the footer and in each group's row, as Odoo does. A list or kanban without records shows its action's `help` (Odoo's `o_view_nocontent`: the first paragraph as title, the rest below, `core/format/actionHelp.ts`); with search facets it offers to remove them instead. The root of a list, kanban or form arch decides what its screen offers, as Odoo's: `create="0"` hides New, `edit="0"` shows every field read-only (and leaves archiving out), `delete="0"` takes Delete out of the gear (`views/shared/archCapabilities.ts`). The server already removes what the user's permissions refuse, so the arch only takes more away.

A kanban field with `invisible="1"` is read for the buttons' modifiers but not shown. Kanban cards carry the object buttons of the arch's `<footer>` (Odoo's card buttons: Activate, Upgrade, Uninstall… in Apps), shown by their `invisible` and run on the card's record; the action they answer is followed like a form button's. An action's `search_default_<filter>` context turns those filters on when it opens without a default favorite.

A search view's `<searchpanel>` (Odoo's search panel) is a sidebar beside the list or kanban: each of its fields lists All and its values with their count among the records the other facets find (`views/controlPanel/searchPanel.ts`), and picking one filters the view, as the Apps' Categories do. The search menu's Favorites are `ir.filters` records (`core/api/favoriteApi.ts`): saving the current search stores its facets' domain and grouping for the action, private or shared with every user, optionally as the default; the default favorite applies when the action opens with no search, and an applied favorite is a facet like the others (`views/controlPanel/collectionState.ts`).

Change password in My Preferences ▸ Security asks for the password (identity check), then the new one twice (`change.password.own`, sent with the button and never stored), and reloads; the devices there are cards with their Log out (`revoke`). The user menu's My Preferences opens the user's preferences form in a dialog (`res.users.action_get`); `widget="CopyClipboardChar"` shows a text with a copy button and `password="True"` hides what a char field shows. A one2many draws its own `<list>` or `<kanban>` sub-view, else the related model's primary one: `mode="kanban"` shows the lines as cards with the buttons of the kanban's `<footer>`, which open in a dialog with the field's own `<form>` (else the related model's form; Save & Close, Discard), and Add opens a new line there with the field's `context` defaults (a company's contacts); a list gives each line its object buttons (the API keys' trash). A card footer may also hold `<a type="open">` (Module Info) and links to a URL field (`<a t-att-href="record.website.raw_value">`, Learn More), and `can_open="0"` keeps cards from opening on click (the Apps, the devices). A `<label for>` followed by `<div class="o_row">` in a group is one row (the language and its Add a language globe, a `type="action"` button whose Font Awesome class becomes a Lucide icon), and the fields and labels of a sentence (`<span>`) read inline, as a contact's possible duplicates. An editable list, whether an action's (`editable="bottom"` on its arch) or a one2many's, edits one row at a time in place (`views/list/editableRow.ts` reuses the form's context and widgets; `views/list/listEditing.ts` saves the row before another is edited); its booleans save at once. A one2many's "Add a line" creates the line pointing back to the record (`relation_field`) with the `default_<field>` values of the field's `context`, and its trash deletes a line; lines are saved at once, so a new record is saved first.

## Settings

`views/settings/` draws Odoo's settings form (`js_class="base_settings"`, `docs/09-settings.md`): `settingsFormView.ts` loads the arch and fields of `res.config.settings`, creates the settings record from `default_get` and reads it back into a `FormContext`, so settings reuse the form's field widgets. `settingsArch.ts` finds the `<app>` sections and decides what the search matches; `settingsNode.ts` renders an app recursively (`settingsBlock.ts` for `<block>`, `searchableSetting.ts` for `<setting>` with its header checkbox, `highlightText.ts` for every text, `developerToolsWidget.ts` and `editionWidget.ts` for Odoo's two widgets). Save confirms the module changes `module_changes` lists (`moduleChangesDialog.ts`), writes the changes, calls `execute` and reloads the page when modules changed; leaving with unsaved changes asks first. Buttons open the action they name (`type="action"`, by id) or the action their method answers (`type="object"`). The UI language follows the user's language. Dates and times read in the formats of the user's language (`lang_parameters` of the session, `res.lang.date_format` and `time_format`, written by `core/format/strftimeFormatter.ts`), as Odoo shows them.
