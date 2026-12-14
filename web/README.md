# Crisol web client

Angular 22 single-page client for the Crisol server. It talks only to the JSON API described in `docs/03-api.md` and renders every screen from the server's menus, fields and view archs.

Everything runs in Docker through the Makefile at the repository root; nothing is installed on the host.

| Command            | What it does                                                                                                                                                                                                                                                                    |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `make web-install` | Installs dependencies with pnpm (through corepack, version pinned in `package.json`).                                                                                                                                                                                           |
| `make web-dev`     | Angular dev server on `WEB_DEV_PORT` (default 5190), proxying `/api` to `CRISOL_SERVER` (default `http://127.0.0.1:8090`, see `proxy.conf.mjs`).                                                                                                                                |
| `make web-build`   | Production build into `web/dist` (`index.html` at its root), which `make serve` hands to the Rust server.                                                                                                                                                                       |
| `make web-test`    | Unit tests (Vitest through the Angular CLI).                                                                                                                                                                                                                                    |
| `make web-format`  | Formats the sources with Prettier.                                                                                                                                                                                                                                              |
| `make web-check`   | Prettier, ESLint, type check, unit tests and production build, with zero warnings.                                                                                                                                                                                              |
| `make e2e-server`  | A throwaway database (`E2E_DATABASE`, dropped first) with `base` and `mail`, served with the built client on `E2E_PORT` (default 8091).                                                                                                                                         |
| `make web-e2e`     | The Playwright suite (`e2e/`) against that server, in Playwright's image: the smoke tests (login, list → form → save, search, a wizard, settings, printing), which delete the records they create so the server can stay up between runs, and the design catalog's screenshots. |

## Stack

Angular 22 (standalone components, zoneless, signals, new control flow), TypeScript 6.0 strict, TanStack Query for all server state, `@angular/aria` and the CDK for menus, tabs and dialogs, Lucide icons as data (the `lucide` package) drawn by one component (`design/icon/iconGlyph.ts`), Tailwind CSS 4 restricted to the design tokens, Transloco for the UI chrome (Spanish by default, English).

## Layout

```
src/
  styles/        tokens.css (the only colors, type scale, radii and shadows), darkTheme.css (the same tokens for
                 `data-theme="dark"`, `core/preferences/themeStore.ts`) and utilities.css
  testing/       test helpers: fake server, component testing, the Contacts backend of the specs
  app/
    core/        no UI: api (client, endpoints, response types, query keys), actions (ActionService,
                 ArchButtonRunner, ActionContext), arch (ArchElementReader, expressions, domains), data
                 (RecordMutations, related tags, currencies), feedback (ErrorReporter, toasts), format, hotkeys,
                 i18n, layout, menus, preferences, registry (the extension tokens), router, session
    design/      presentational components without business logic (button, input, search box, menu, dialog…)
    views/       the generic view engines: collection (an action's records), search, controlPanel, list, kanban,
                 form (host, nodes, widgets/basic|relational|binary), settings, dialogs, shared
    shell/       app shell, navbar, systray, home launcher, command palette (Ctrl K)
    addons/      one folder per server module with screens of its own, each with its provideX():
                 base (access rights, timezone, the settings widgets), mail (chatter, inbox, activities)
    pages/       one component per route: login, reset password, home, action stack, not found
```

Imports point down the layers only, `core ← design ← views ← shell ← addons ← pages` (and the app), and an addon
never imports another; ESLint's `no-restricted-imports` fails the build otherwise (`eslint.config.js`). State lives in
three places only: what the server knows in TanStack Query (keys in `core/api/queryKeys.ts`, writes through
`RecordMutations`), what a screen knows in a service provided by its component (`FormContext`,
`CollectionController`), and the session's preferences in root services.

## Extending the client

Apps add to the client without touching its core, through the tokens of `core/registry/registryTokens.ts`. Every
entry names the server module it belongs to (`module`), so it only shows while that module is installed (the session's
`modules`), and loads its component in its own chunk on first use:

| Token             | What it adds                                                                                     | Drawn by                            |
| ----------------- | ------------------------------------------------------------------------------------------------ | ----------------------------------- |
| `fieldWidgets`    | A field widget: `widget="..."` in archs, or the editor of field types                            | `FieldNode` (`FieldWidgetResolver`) |
| `viewTypes`       | A way to show an action's records (`list`, `kanban`; `calendar`, `pivot`…) and its switcher icon | `CollectionBody`                    |
| `settingsWidgets` | A `<widget name="..."/>` of the settings form                                                    | `SettingsNode`                      |
| `systrayItems`    | An icon of the navbar's systray                                                                  | `Systray`                           |
| `formChatter`     | What a form shows beside its sheet for `<chatter/>`                                              | `FormView`                          |
| `clientActions`   | A dialog for a client action tag a method answers (`mail_template_preview`)                      | `ClientActionLauncher`              |

Routes go to Angular's `ROUTES` with `canMatch: [ModuleGuard.installed('<module>')]`, before `provideRouter`.

A future `sale` addon would be `addons/sale/provideSale.ts`, listed in `appConfig.ts` beside `provideMail()` (and
its folder in the ESLint list of addons):

```ts
export function provideSale(): Provider[] {
  const module = 'sale';
  return [
    RegistryTokens.provideFieldWidgets([
      {
        module,
        name: 'sale_order_lines',
        load: () => import('./widgets/orderLines').then((loaded) => loaded.OrderLines),
      },
    ]),
    RegistryTokens.provideViewTypes([
      {
        module,
        viewType: 'pivot',
        icon: 'grid',
        label: 'views.pivot',
        load: () => import('./pivot/pivotView').then((loaded) => loaded.PivotView),
      },
    ]),
    RegistryTokens.provideSystrayItems([
      {
        module,
        name: 'sale.quotations',
        sequence: 30,
        load: () => import('./systray/quotations').then((loaded) => loaded.Quotations),
      },
    ]),
  ];
}
```

A view type component injects `CollectionController` (records, groups, columns, `openRecord`, `createRecord`; its queries come from `CollectionQueries`, the shown optional columns from `OptionalColumnChoice` and the pager label from `CollectionPager`) and
shows its own skeleton while `loading()` (the first grouping of its records); a field widget extends `FieldWidget`.

## URLs

The router lives under `/crisol`. The menu is not in the URL: the URL is the breadcrumb stack, one `[active_id/]<path>[/<id>|/new]` group per entry, where `<path>` is the action's `path` (`docs/03-api.md`).

| Screen                                                                     | URL                                                      |
| -------------------------------------------------------------------------- | -------------------------------------------------------- |
| Login (and its second step when a second factor is due)                    | `/login`                                                 |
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

- `core/router/crisolUrl.ts` serializes and parses the stack (`ActionStackEntry`: `path`, `activeId`, `resId`). As, a number or `new` after a path is that entry's record and a number before a path is its active id; `/crisol/contacts/5` is the stack `contacts` (list) → `contacts` record 5, and the list entry folds into the record's when serialized. Any other segment (`action-…`, `m-…`, model names, ids not next to a path) makes the URL not found.
- `core/router/actionStack.ts` builds the moves: open a record from a list (`withRecord`), pager and "New" in a form (`withRecordReplaced`), back to the previous breadcrumb (`parent`).
- `core/router/actionResolver.ts` finds each path among the actions of `GET /api/v1/navigation`; an unknown path shows the not found page. The app (navbar) is the one whose menus open the deepest action of the stack deduces it from the action.
- An action whose only view mode is `form` shows the settings form of its model; its URL anchor names the app shown.
- Every state lives in the URL, so reload and the browser's back and forward buttons restore any screen.
- The screen shown stays while the next one loads out of sight (`pages/actionStack/screenSwitch.ts`): the action page, the form and the settings each say when their views, records and breadcrumb names have loaded (`screenReady`), and the next screen then takes the place of the previous one, complete. Only a first load with nothing to show draws a skeleton. Within a list the pager and the search keep the records shown until the next ones arrive, and switching between list and kanban loads the other view's arch and records first (`CollectionController.switchView`).
- The «Loading…» pill at the bottom right (`design/loadingIndicator`) is the one loading indicator: it shows while any request to the server is on its way for longer than 400 ms, whatever sent it, as the API client counts them all (`core/api/pendingRequests.ts`).
- An action opened from a record (`ActionStack.withAction`) whose `context` names `active_model_field` and `active_id_field` lists only the records pointing at it: `attachments` under a contact shows `res_model = res.partner` and `res_id = 5`, and its Upload button attaches the files to that contact.

## Conventions

- File names in camelCase, classes in PascalCase without suffixes, selectors `crisol-` + kebab case.
- One component, service or type family per file; templates inline up to about 40 lines, otherwise a sibling `.html`.
- `input()`, `output()`, `model()`, `inject()`, `computed()`; OnPush everywhere; no manual subscriptions in components.
- No component stylesheets: Tailwind classes built only from the tokens. Every visible string goes through Transloco.
- Type assertions live only in `core/api/serverJson.ts`, where the server JSON is trusted to match the contract.

## Responsiveness

A click never looks dead, and each screen costs as few round trips as possible, which is what a distant user feels:

- **Screens.** `ScreenSwitch` shows a screen of another app at once, with its skeleton (list, kanban, form, settings); within the same app the previous screen stays up to 150 ms, so a quick answer swaps them without a flash. Waits longer than 400 ms show the loader in the bottom-right corner (`LoadingIndicator`); there is no top progress bar.
- **Code.** The stack page loads while signing in (`FlaggedRoutePreloading`), and every installed view, widget and addon loads while the browser is idle (`AddonPreloader`).
- **Metadata.** Fields, views, navigation and favorites are kept in IndexedDB under the session's `metadata_version` (`MetadataCache`, `docs/03-api.md`), and the fields, views and favorites each app opens with are fetched while idle (`MetadataPrefetcher`). An action's favorites are asked with its fields and views, not after them.
- **Budgets.** `e2e/responsiveness.spec.ts` delays every request by 500 ms and counts the round trips, one after the other, of signing in, opening an app (first time, again, after a reload), the settings and a record, against the budgets at its top; it also checks that an app shows its name and skeleton while the server has not answered. Lower a budget when a change saves a round trip; never raise one without saying why in the commit.

## Menus and developer mode

The navbar shows the menus of `GET /api/v1/navigation` as the server sends them (`core/menus/menuStore.ts`; `core/api/menuApi.ts` fetches the actions and menus once and gives each menu its action): a leaf is a link, a submenu a dropdown with one section per nested submenu, and the Settings app starts with General Settings (its first menu). The client hides nothing on its own: which menus a user sees is decided by their groups on the server. Developer mode (Settings ▸ General Settings ▸ Developer Tools, kept in this browser by `core/preferences/developerModeStore.ts`) sends `X-Crisol-Debug: 1` with every request, so the menus and view elements of Technical Features (`base.group_no_one`) come back for internal users; the navigation and view queries key on it, so switching it fetches them again. Without it the Settings navbar reads General Settings and Users & Companies; with it, Translations and Technical are added, and Users & Companies lists Groups and Privileges. Currencies and their rates are in Contacts ▸ Configuration ▸ Localization until Invoicing exists.

The design catalog (`/crisol/design-catalog`, developer mode only, `pages/designCatalog/`) draws every component with the real components, labelled and in each state (normal, hover, focus, pressed, disabled, read-only, invalid, empty, loading), on sample models an in-memory backend answers (`sample/`, scoped to the page by `SampleBackendProviders` with its own query cache, so nothing reaches the database); the navbar and app grid show the session's menus. The e2e suite compares each section, in the light and the dark theme, with the baselines of `e2e/designCatalog.spec.ts-snapshots` (after a deliberate change, `make web-e2e ARGS="--update-snapshots=changed designCatalog"` against `make e2e-server` rewrites the baselines that differ; `=all` would rewrite every one with sub-pixel noise).

The theme follows the system's light or dark preference until the user picks one with Dark mode in the user menu (`core/preferences/themeStore.ts`, kept in this browser); dark is the same tokens with other values (`styles/darkTheme.css`), so components never name a theme. Toasts show at the top right under the navbar in four tones (`ToastStore`: success, info, warning, danger), and dialogs lead their footer with the primary button on the left.

An action whose `target` is `new` (a wizard such as Explain Access) opens in a dialog over the screen the user came from (`pages/dialogAction/dialogActionPage.ts`), and the actions bound to a model (`binding_model`) are entries of its form's gear, opened with the record in the field their context's `active_id_field` names. The user form's See as this user answers the `see_as_user` client action: while it is active, every request carries `X-Crisol-Simulate-User` (`core/session/simulationStore.ts`) and a banner offers the way back. With more than one company, the navbar's company switcher (`shell/companySwitcher.ts`) shows them as a tree of companies and branches: the ticked ones are worked in at once and the name clicked becomes the current one; the choice is kept in `core/session/activeCompaniesStore.ts`, sent as `X-Crisol-Companies` and applied by reloading when the menu closes.

The buttons and statusbar of the arch's `<header>` form the bar above the sheet (on a phone the first button stays and the rest go to a «⋯» menu, and the statusbar shows only the current step, opening the others); buttons elsewhere in the sheet flow inline. Fields have no box, a line under them on hover and in the accent on focus (`design/input`), read-only values as plain text, labels in medium ink with the «?» of their help, and after a failed save the invalid ones with a red line and label (no asterisk on required fields nor background on edited ones). Every dropdown of a field (selection, many2one, many2many tags, privileges) is one combobox (`design/combobox`): its list hangs from the field's left edge, as wide as its longest choice, and flips above it without room. Dates and datetimes are typed in the language's pattern or as shortcuts (today, +3d, 24/12: `DateShortcutParser`) or picked in `design/datePicker` with its month, year and decade views and, for a date and time, its hour and minutes (`StrftimeParser` reads them back), amounts show their currency also while edited, and a many2one offers its caret, the internal link to the record, eight records, then «Search more…» (`views/dialogs/selectRecordDialog.ts`, the model's list with its search, pager and, for a many2many, checkboxes), «Create "…"» and «Create and edit…». Form views are metadata driven: the chatter shows only when the arch has the `<chatter/>` after the sheet, as the contact form does, and the model inherits `mail.thread`: the chatter (messages, notes with mentions, followers, activities, `addons/mail/chatter/`, `docs/11-messaging.md`), polled every 30 seconds until the real-time bus exists; on any other model nothing shows. Every form host (form view, form dialog, settings, edited list row) shares one lifecycle: `views/form/host/formLoader.ts` loads the fields, arch and record, `formSync.ts` keeps them in the host's `FormContext` (another record drops the edits, a new record starts with its defaults), `unsavedChanges.ts` asks before leaving or closing the tab, and Ctrl+S goes through `core/hotkeys/hotkeyRegistry.ts`. The edited values are one signal map keyed by field name (`views/form/host/formState.ts`) and each field type has a widget registered by `views/form/widgets/provideFormWidgets.ts` (checked against the API's field types at compile time) and resolved by `core/registry/fieldWidgetResolver.ts`; `widget="..."` picks a named one instead (`user_privileges`, `image`, `binary`, `attachment_preview`, `code` (with `options="{'mode': 'xml'}"` a view architecture shows one element per line, indented), `boolean_toggle`, `color_picker`, `image_url` (an image whose address a char field holds, as the QR code of the two-factor activation), `char_lookup` (a text input with a button that sends it to the model method `options` names and fills the form with the values it answers, as `l10n_pe`'s Look up RUC/DNI), `timezone_mismatch` (the timezone with a warning when it is not the browser's, and the time it is there), `many2many_tags` (the tags in their colors with `options="{'color_field': 'color'}"`, also in lists and kanban cards, read in one batch per related model by `core/data/relatedTagsLoader.ts` and cached under the related model, so renaming a tag shows at once), and `email`, `phone` and `url`, whose icon sends, calls or visits and which ask the server's onchange once the input loses the focus (a phone is formatted when complete), a phone with `options="{'enable_sms': True}"` adding the SMS button (saves the record and opens Send SMS)). As, a many2many without widget is a list of its records (the users of a group) with a remove button per row and Add a line, and `mode="kanban"` shows them as cards; in an edited list row it shows its tags. Arch attributes are read by `core/arch/archElementReader.ts` (one reading of booleans, classes, `options` as a Python dict and `digits`): `digits="[12, 6]"` sets the decimals of a number, and a list arch's `decoration-muted` mutes the rows it holds for (an inactive currency). In lists and kanban cards a selection reads as text and becomes a badge only with `widget="badge"`. `binary_size` writes a byte count as a size (`32 bytes`, `1.21 KB`) wherever it shows, and a kanban's `image_mimetype` field is the card's portrait as the icon of the file's type (`design/icon/mimetypeIcon.ts`). In lists, booleans show a read-only checkbox, `boolean_toggle` a switch that saves the record at once and `color_picker` the color's dot, `widget="priority"` its stars (also in forms and kanban cards) and `widget="badge"` a badge in the tone of the field's `decoration-*`. A form's `<widget name="web_ribbon"/>` is the ribbon across the sheet's corner, and a kanban's `<progressbar field colors sum_field>` splits and sums each column.

An address block of a group (`<span class="o_td_label">` or `<label>` followed by `<div class="o_address_format">`, company and bank forms) is one row (`views/form/nodes/addressNode.ts`): the label beside the fields, one per line except city, state and zip, which share a line in the order the server gave them after the company's country.

When the user changes a field that a computed field of the form depends on (`depends` in `GET /fields`), or a computed field with an inverse, `FormContext.fieldChanged` asks the server's onchange (`docs/03-api.md`) and the values it answers join the edited ones, so the form shows them at once and saving sends them.

Every arch button (form header and sheet, dialog footer, kanban card, one2many line, settings) runs through `core/actions/archButtonRunner.ts` on the `ArchButtonHost` of where it sits (`FormButtonHost`, `RecordButtonHost`, `SettingsButtonHost`), so each kind of button behaves the same everywhere. Object buttons (`<button type="object">`) save the record, call the method with their `context` dict as arguments and follow the action it answers through `core/actions/actionService.ts`: `reload` reloads the page, a window action with `target: new` opens its form in a dialog (`views/dialogs/formDialog.ts`: the sheet, the `<footer>` buttons, `default_<field>` context values on a new record, the form view the action names in `views`), and any other window action opens above the screen of the button in the breadcrumbs (a kanban card's too). A dialog's object button saves its record, calls the method and closes the dialog with the answer, which is followed in turn (a wizard leading to the next one); `special="cancel"` closes it. Texts between elements (`<p>`, `<h3>`, `<strong>`, `<code>`) render in forms, so wizards keep their sentences.

Files and images go through `core/api/contentApi.ts` (multipart uploads) and `core/api/contentUrls.ts` (URLs of `docs/03-api.md`, "Files and images"). Image and binary widgets store a picked file with `POST /api/v1/content` and keep its checksum as the field value, saved with the record; `class="oe_avatar"` sets the image left of the title and 20 Enterprise (initials when empty). An image field in a list arch is the avatar of the first column, `widget="many2one_avatar"` the avatar of the linked record, the first image field of a kanban arch the card's portrait, and the user menu shows the user's `image_128`; images load at 128 px with the checksum as cache key, and `crisol-avatar` falls back to initials. As, a model whose arch has no image gets no avatar nor portrait. The chatter's paperclip counts the attachments of a saved record and opens them (`addons/mail/chatter/attachmentsButton.ts`).

A list sums a numeric column only when its arch says `sum="..."` (or averages it with `avg="..."`), in the footer and in each group's row. A list or kanban without records shows its action's `help`; with search facets it offers to remove them instead. The root of a list, kanban or form arch decides what its screen offers: `create="0"` hides New, `edit="0"` shows every field read-only (and leaves archiving out), `delete="0"` takes Delete out of the gear (`core/arch/archCapabilities.ts`). The server already removes what the user's permissions refuse, so the arch only takes more away.

An action whose `view_mode` lists `pivot` or `graph` adds them to the switcher (`views/pivot/`, `views/graph/`, sharing `views/aggregation/`). Their arch names the groupings and measures: `<pivot><field name="user_id" type="row"/><field name="date_deadline" type="col" interval="month"/><field name="amount" type="measure"/></pivot>`, and `<graph type="bar|line|pie" order="asc|desc" stacked="0">` with its groupings in order (the first on the axis, the second as series) and its `type="measure"`. A search grouping replaces the rows. Their bar follows the interface proposal: Measures first, then the pivot's Flip axes, Expand all and Download (not ready yet) or the chart's type and order as segmented controls (`design/segmentedControl`, also `widget="selection_badge"` with four options or fewer), and the chart's caption on the right; headers fold with chevrons, bars carry their value and series take the tag colours. Both read `POST /models/{model}/read_group_combinations`: the pivot asks once per prefix of rows and columns, so expanding a header by any groupable field, collapsing it, flipping the axes or adding a measure needs no call per cell, and the chart once with its groupings. Measures are the count and the stored integer, float and monetary fields that are no reference (`views/aggregation/measures.ts`). An action listing `calendar` shows its records by day (`views/calendar/`): `<calendar date_start="date_deadline" date_stop="..." color="user_id" mode="month|week">` with the field that titles each record; Today, the arrows and Week or Month move it, the month view lists three records a day and its day numbers open their week, the week view places records by hour with an all-day row, and the mini month beside it marks the busy days. It reads only the records of the range shown (500 at most). mail adds the `activity` view (`addons/mail/activityView/`): one row per record, titled by the first fields of `<activity>`, and a column per activity type with the share of records that have one; each cell shows the soonest activity, late in red, today in amber, planned with its date and how many more there are, and an empty cell offers to open the record to plan one. A cell, a bar, a point or a slice opens its records in the list behind a facet with its labels (`CollectionState.drillDown`). The pager is hidden there.

A kanban field with `invisible="1"` is read for the buttons' modifiers but not shown. Kanban cards carry the object buttons of the arch's `<footer>`, shown by their `invisible` and run on the card's record; the action they answer is followed like a form button's. An action's `search_default_<filter>` context turns those filters on when it opens without a default favorite.

A search view's `<searchpanel>` is a sidebar beside the list or kanban: each of its fields lists All and its values with their count among the records the other facets find (`views/search/searchPanel.ts`), and picking one filters the view, as the Apps' Categories do. The search menu's Favorites are `ir.filters` records (`core/api/favoriteApi.ts`): saving the current search stores its facets' domain and grouping for the action, private or shared with every user, optionally as the default; the default favorite applies when the action opens with no search, and an applied favorite is a facet like the others (`views/search/collectionState.ts`).

A window action bound to a model shows in the form's gear and the list's Actions menu; it opens with the record or the selected records, as `default_<field>` values named by its context's `active_id_field` (the first) and `active_ids_field` (all of them, for a many2many). `widget="additional_identifiers"` edits a JSON of identifiers by type (a type select, the value and a trash button per row, Add identifier), its types from `res.partner.additional_identifier_types`. `widget="partner_merge"` lists the contacts of `partner_ids` with a radio for the destination, their email, city, tax ID and documents. `widget="change_password_users"` lists the users of `user_ids` with a password box each and keeps the passwords written as JSON in its form-only field. Change password in My Preferences ▸ Security asks for the password (identity check), then the new one twice (`change.password.own`, sent with the button and never stored), and reloads; the devices there are cards with their Log out (`revoke`). The user menu's My Preferences opens the user's preferences form in a dialog (`res.users.action_get`); `widget="CopyClipboardChar"` shows a text with a copy button and `password="True"` hides what a char field shows. A one2many draws its own `<list>` or `<kanban>` sub-view, else the related model's primary one: `mode="kanban"` shows the lines as cards with the buttons of the kanban's `<footer>`, which open in a dialog with the field's own `<form>` (else the related model's form; Save & Close, Discard), and Add opens a new line there with the field's `context` defaults (a company's contacts); a list gives each line its object buttons (the API keys' trash). A card footer may also hold `<a type="open">` (Module Info) and links to a URL field (`<a t-att-href="record.website.raw_value">`, Learn More), and `can_open="0"` keeps cards from opening on click (the Apps, the devices). A `<label for>` followed by `<div class="o_row">` in a group is one row (the language and its Add a language globe, a `type="action"` button whose Font Awesome class becomes a Lucide icon), and the fields and labels of a sentence (`<span>`) read inline, as a contact's possible duplicates. An editable list, whether an action's (`editable="bottom"` on its arch) or a one2many's, edits one row at a time in place (`views/list/editing/editableRow.ts` reuses the form's context and widgets; `views/list/editing/listEditing.ts` saves the row before another is edited); its booleans save at once. A one2many's "Add a line" creates the line pointing back to the record (`relation_field`) with the `default_<field>` values of the field's `context`, and its trash deletes a line; lines are saved at once, so a new record is saved first.

## Settings

`views/settings/` draws the settings form (`js_class="base_settings"`, `docs/09-settings.md`): `settingsFormView.ts` loads the arch and fields of `res.config.settings`, creates the settings record from `default_get` and reads it back into a `FormContext`, so settings reuse the form's field widgets. `settingsArch.ts` finds the `<app>` sections and decides what the search matches; `settingsNode.ts` renders an app recursively (`settingsBlock.ts` for `<block>`, `searchableSetting.ts` for `<setting>` with its header checkbox, `highlightText.ts` for every text, the settings widgets come from `addons/base` (`res_config_dev_tool`, `res_config_edition`, `res_config_invite_users`)). Save confirms the module changes `module_changes` lists (`moduleChangesDialog.ts`), writes the changes, calls `execute` and reloads the page when modules changed; leaving with unsaved changes asks first. Buttons open the action they name (`type="action"`, by id) or the action their method answers (`type="object"`). The UI language follows the user's language. Dates and times read in the formats of the user's language (`lang_parameters` of the session, `res.lang.date_format` and `time_format`, written by `core/format/strftimeFormatter.ts`) shows them.

Values read the same in every view (list cell, mobile row, kanban card, read-only field, settings): each field gets a `FieldPresentation` once from its arch element (widget, `digits`, the `currency_field` of an amount) and `core/format/fieldFormatter.ts` writes it by type through `NumberFormatter`, `DateTimeFormatter` (also the chatter's times and days), `SizeFormatter` and `MonetaryFormatter` (the record's currency symbol, side and decimals from `core/data/currencyStore.ts`).
