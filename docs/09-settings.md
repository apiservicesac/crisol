# 09 · Settings

Crisol's settings work like Odoo 19's (with Odoo 20's typed parameters): one transient model, `res.config.settings`, whose fields say where their value lives, and one inheritable form view to which every module adds its section. The web client draws it like Odoo's settings form.

## The model

`res.config.settings` is transient (`#[model(transient)]`, Odoo's `TransientModel`): its rows are temporary, and creating rows of a transient model deletes the ones written more than an hour ago (`TransientVacuum`; `TransientVacuum::vacuum_all` also runs daily in base's auto-vacuum, `docs/10-jobs.md`). Administrators (`base.group_system`) may read, create and write their own rows.

Modules add fields with `#[extend(model = "res.config.settings")]` (or `<model inherit="res.config.settings">` in XML-only modules). The name and the parameters of a field decide what saving does, exactly as Odoo's `_get_classified_fields`:

| Field | Parameters | On save (`execute` → `set_values`) | Read (`default_get`) |
|---|---|---|---|
| `default_<field>` | `default_model = "res.partner"` | `ir.default` of `<field>` on that model, for everyone (`DefaultValues::set`) | the stored default |
| `group_<name>` (boolean or `"0"`/`"1"` selection) | `implied_group = "sale.group_discount"`, `group = "base.group_user"` (default; several comma separated) | the groups imply the implied group, or stop implying it (Odoo's `_apply_group` / `_remove_group`); groups switched off go first | whether every group implies it |
| `module_<name>` (boolean or selection) | — | the module is marked `to install` (with its dependencies) or `to remove` (with the installed modules that depend on it) | whether it is installed |
| any other name | `config_parameter = "sale.validity_days"` | `ir.config_parameter`, typed by the field: blank texts and zero numbers unset it, as in Odoo | the parameter, else the field's default |
| `related = "company_id.<field>"` | — | written on the current company when the field is written (the ORM's writable related fields) | read through `company_id` (the current company) |
| anything else | — | the module's `set_values` override | the module's `get_values` override |

```rust
#[extend(model = "res.config.settings")]
pub struct SaleSettings {
    #[field(string = "Default Quotation Validity", config_parameter = "sale.default_validity_days", default = 30)]
    pub quotation_validity_days: i64,
    #[field(string = "Discounts", implied_group = "sale.group_discount_per_so_line")]
    pub group_discount_per_so_line: bool,
    #[field(string = "Margins")]
    pub module_sale_margin: bool,
}
```

`group` and `implied_group` are refused on fields that are not boolean or selection (registry and macro); a `default_*` field without `default_model`, a `group_*` field without `implied_group` or a `config_parameter` on a field kind Odoo does not store are definition errors when the settings are read.

Methods of `res.config.settings` (API: `POST /api/v1/models/res.config.settings/call/<method>`):

- `default_get` (read): the current value of every setting, API encoding (a many2one is its id); `get_values` (private, overridable) adds the values of the other fields. Base's adds General Settings' counts and company card.
- `execute` (write, on the settings record): `set_values` (private, overridable), then the module marks; answers Odoo's client action `{"type": "ir.actions.client", "tag": "reload"}`.
- `module_changes` (read): `{"install": ["sale"], "uninstall": []}` → the modules saving would install and uninstall, dependencies and dependents included, as `[{"name", "summary"}]`, for the confirmation of the web client.
- `open_company` and `open_new_user_default_groups` (read): window actions (`{"type": "ir.actions.act_window", "res_model", "res_id", ...}`) for General Settings' buttons.

### Installing and uninstalling from the settings

Modules are compiled into the binary (or read from the addons path), so every module is available; the registry knows their manifests (`Registry::available_modules`). `execute` only marks `ir.module.module` rows with Odoo's states. After a write method call commits, the server (`ModuleOperations`) applies the marks: it deletes every record of the modules to remove (by their external identifiers, `noupdate` ones included, through `OrphanCleaner::remove_module_data`), builds a registry with the new set of modules, installs and updates them all in one transaction and replaces its registry for the next requests and jobs (`RegistryHandle`, `crisol-orm`). The web client reloads. Tables and columns of uninstalled modules stay, as Crisol's schema synchronization never drops them; reinstalling finds them again. A server process only knows the changes it applied: with several processes, restart the others.

### Apps

Every available module has an `ir.module.module` row: installing or updating writes the installed ones as `installed` and the others as `uninstalled` (Odoo's `update_list`), so Settings ▸ Apps (`base.action_modules`, path `apps`, Odoo's Apps action, opened on its Apps filter by `search_default_app`) lists them with the Apps, Extra, Installed and Not Installed filters. As in Odoo 19, administrators get on each card and form:

| Button | Method | Effect |
|---|---|---|
| Activate | `button_immediate_install` | marks the module and its dependencies `to install`; answers `reload` |
| Upgrade | `button_immediate_upgrade` | marks the installed module `to upgrade`; the server updates the modules (all of them, in one pass) |
| Uninstall… | `button_uninstall_wizard` | opens `base.module.uninstall` in a dialog listing the module and the installed modules that depend on it; its Uninstall (`action_uninstall`) marks them `to remove` and answers `reload` |

The marks are applied by the server after the request commits, as for the settings (above). `base` cannot be uninstalled. Odoo's Documents to Delete list has no equivalent: Crisol keeps the tables of uninstalled modules and deletes only their records.

## System parameters and defaults

`ir.config_parameter` stores one text per key (Settings ▸ Technical ▸ Parameters ▸ System Parameters). Code reads and writes it with types, as Odoo 20:

```rust
let days = ConfigParameters::get_int(environment, "sale.default_validity_days").await?.unwrap_or(30);
ConfigParameters::set_bool(environment, "base_setup.show_effect", Some(true)).await?;   // stored "True"
```

Missing, blank or mistyped values read as `None`; `set_*(.., None)` leaves the parameter blank.

`ir.default` keeps user-defined defaults (Settings ▸ Technical ▸ Actions ▸ User-defined Defaults): a JSON value per field, for everyone, a user or a company. `DefaultValues::set` and `get` write and read them; base registers `DefaultValues` as a defaults provider, so the ORM applies them at create (one query per create call and model): the current user's default wins over the current company's, which wins over the one for everyone. Defaults with a condition are kept but only read explicitly. Many2many values are id lists.

New users without groups get Internal User and the groups implied by *Default access for new users* (`base.default_user_group`, a `noupdate` group), as Odoo's `_default_groups`; Settings ▸ Permissions ▸ Default Access Rights opens it.

## The view

`base.res_config_settings_view_form` is an empty `<form string="Settings" class="oe_form_configuration" js_class="base_settings"/>`. Each module adds its app with an extension view, with Odoo's tags and attributes:

```xml
<record id="res_config_settings_view_form" model="ir.ui.view">
    <field name="name">res.config.settings.view.form.inherit.sale</field>
    <field name="model">res.config.settings</field>
    <field name="inherit_id" ref="base.res_config_settings_view_form"/>
    <field name="arch" type="xml">
        <xpath expr="//form" position="inside">
            <app string="Sales" name="sale" logo="shopping-bag">
                <block title="Pricing" name="pricing_setting_container">
                    <setting id="discount_sale_order_lines" string="Discounts"
                             help="Grant discounts on sales order lines" company_dependent="1">
                        <field name="group_discount_per_so_line"/>
                    </setting>
                </block>
            </app>
        </xpath>
    </field>
</record>
```

- `<app string name logo>`: an entry of the sidebar; `logo` is a Lucide icon name, like the `web_icon` of root menus (the app takes the color of the root menu with the same icon).
- `<block title help name id>`: a titled section of settings in two columns.
- `<setting string help documentation company_dependent invisible id title>`: one setting; a boolean field as its first field becomes the checkbox left of its title (whose label is `string`, else that field's). `documentation` shows a link when it is an absolute URL; `company_dependent="1"` shows that the value belongs to the current company.
- Inside settings: fields (read-only ones show their value as text), `<button type="action" name="%(module.action_xml_id)d">` (served with the action id, `docs/03-api.md`) and `<button type="object" name="method">` (`class="btn-link"` draws a link with an arrow), text and `invisible` expressions as in any form, and the widgets `res_config_dev_tool` (Developer Tools: turn developer mode on or off) and `res_config_edition` (About: version and license).
- `groups="..."` hides any of them like in other views.

The action is `base.action_general_configuration` (`path = settings`, context `{"module": "general_settings"}`), opened by Settings ▸ General Settings (`base.menu_config`, sequence 0). `/crisol/settings` opens it on its `module` app, `/crisol/settings#<app name>` on another one.

## General Settings

Base carries Odoo's `base_setup` view (`base.res_config_settings_view_form_general`), app `general_settings`, keeping its block and setting ids so modules can add to them:

| Block | Content |
|---|---|
| Users | Invite New Users (`res_config_invite_users`: `res.users.web_create_users`, which `auth_signup` makes email the invitation, `docs/11-messaging.md`), active internal users (members of a group implying Internal User), Manage Users |
| Languages | Active languages, Add Languages (the inactive languages, to activate one), Manage Languages (developer mode) |
| Companies | Current company: name, address, country and tax id, Update Info; companies count, Manage Companies |
| Contacts | Send SMS (`module_sms`), where `sms` adds its provider (`docs/12-phone-sms-and-sign-in.md`) |
| Permissions | Default Access Rights, API Keys (administrators), Enforce two-factor authentication (`auth_totp_mail`) |
| Peru | RUC/DNI Lookup (`l10n_pe`): the SUNAT/RENIEC query service of the contact form |
| Developer Tools, About | the two widgets |

General Settings ▸ Companies also has Document Layout (Configure Document Layout, `docs/13-reports.md`). Not there yet: inter-company rules (with accounting), import and export (no import module). Odoo's partner autocomplete, integrations (OAuth, LDAP, Unsplash, reCAPTCHA, Turnstile, geolocation), profiling and PWA blocks are left out.

## Web client

`web/src/app/views/settings/settingsFormView.ts` draws any action whose only view mode is `form` (Odoo's settings actions): it calls `default_get`, creates the settings record from it and reads it back, then renders the apps of the form arch: the sidebar (a row of chips on phones), the search box (case and accent insensitive; settings and blocks that do not match hide, matches are marked, a block found by its title shows all its settings; while searching every app shows its matches), Save and Discard in the control panel, Ctrl+S, and a confirmation before leaving with unsaved changes. Saving lists the modules `module_changes` returns and asks first (`moduleChangesDialog.ts`), writes the changes, calls `execute`, and reloads the page when modules changed (the menus, views and models are new) or the settings otherwise. Object buttons open the window action their method answers; action buttons open their action, both above the settings in the breadcrumbs.

## Records a module no longer ships

At every install or update (`ModuleInstaller`, so `crisol module-install` too, which now always updates the modules already installed with the ones it is given), the records of the updated modules whose external identifier was not loaded by their data files this time and is not `noupdate` are deleted with their identifier, newest first (`OrphanCleaner`, Odoo's `_process_end`). A record that also has an identifier of another module only loses this one. A deletion a `restrict` link refuses is rolled back to a savepoint and listed in `InstallReport::orphans_kept` (the command prints them); the update goes on. Reflection rows (`ir.model`, `ir.model.fields`, options) are left to the reflection. An empty many2one in a data file (`<field name="parent_id"/>`) clears the link, so a record can move to the top level when ids are renamed.

## Renamed external identifiers

A module that renames the external identifier of a record lists the rename in a CSV file returned by `Module::renamed_identifiers()` (compiled modules embed it with `include_str!`, by convention `migrations/renamed_identifiers.csv`):

```csv
old_id,new_id
base.country_pe,base.pe
base.currency_pen,base.PEN
```

Before any data file loads, `ExternalIdentifierRenamer` gives each old identifier still in `ir.model.data` its new name in one statement, keeping `res_id` (Odoo's `rename_xmlid` in a pre-migration). The data file then updates the same record under the new name, so partners, companies and anything else linked to it keep working, and the orphan cleanup finds nothing to delete. An old identifier that is not in the database (a new installation, or a second update) or whose new name already exists is left alone, so the file can stay in the module for as long as older databases may need it. `InstallReport::identifiers_renamed` counts the renames, and `crisol module-install` prints it.
