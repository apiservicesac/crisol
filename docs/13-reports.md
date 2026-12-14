# 13 · Reports

Phase 2.8 prints records: a QWeb template (`ir.ui.view` of type `qweb`) renders the records to HTML inside the company's document layout, and a PDF engine prints that HTML. The QWeb engine is general (`crisol-qweb`): email templates use it too, and the portal and the website will.

## The pieces

| Piece | Where | Usual name |
|---|---|---|
| QWeb engine: expressions, directives, escaping, `t-call`, inline templates | `crates/crisol-qweb` | `ir.qweb` |
| Templates over records: fields, `t-field` formats, caches | `base` (`QwebRendering`, `RecordQwebContext`, `QwebFieldFormatter` with `QwebMonetary`, `QwebLocalTime`, `QwebImage` and `QwebContactFormatter`, `QwebTemplateStore`) | `ir.qweb`, `ir.qweb.field.*` |
| `ir.actions.report`, `report.paperformat`, printing, attachments, the batch job | `base` | `ir.actions.report`, `report.paperformat` |
| The PDF engine interface | `crisol-hooks` (`PdfEngine`, `PdfDocument`, `PdfPaper`; `PdfEngines::install` puts one in the environment's services) | The `_run_pdf_engine` |
| Paper Muncher as a sandboxed process | `crates/crisol-pdf` (`PaperMuncherPdfEngine`) | The `base_report_paper_muncher` |
| Layouts, `report.layout`, Configure Document Layout | `web` (installed with `base`) | `web` |
| Print menu, downloads, the wizard's widgets | web client | `web` |

## QWeb

Templates are XML. In data files they are written: a template becomes an `ir.ui.view` whose arch is `<t t-name="id">` around its content (type `qweb`, no model), an extension one whose arch holds its `xpath` specs; both keep their whitespace, which QWeb outputs. Extensions apply as for other views (`docs/15-writing-a-module.md`); `primary` templates are not supported.

Directives:

| Directive | |
|---|---|
| `t-if`, `t-elif`, `t-else` | chains of siblings; with `t-foreach` on the same element, `t-if` is evaluated for each item |
| `t-foreach` + `t-as` | lists, recordsets (one record at a time), dicts (`x` the key, `x_value` the value), integers (`range`); `x_index`, `x_size`, `x_first`, `x_last`, `x_odd`, `x_even`, `x_parity`, `x_value` |
| `t-set` + `t-value` / `t-valuef` / content | on `<t>`; without value, the rendered content as Markup |
| `t-out` | escaped unless the value is Markup; `None` and `False` show the element's content instead; `t-out="0"` is the content of a `t-call` |
| `t-field` | a field of a single record, formatted by its type or `t-options="{'widget': ...}"` |
| `t-call` | on `<t>`; the called template gets a copy of the variables, the attributes as variables (`name="expr"`, `name.f="format"`, `t-args`), the variables its content sets (`<t t-set="address">`) and its content as `0`; `t-lang` (or `t-options-lang`) renders it in a language; `t-call="{{ view.id }}"` calls a view by id |
| `t-att`, `t-att-x`, `t-attf-x` | attributes from expressions and format strings (`{{ }}`, `#{ }`); `None` and `False` leave the attribute out |
| `t-options`, `t-options-x` | options of `t-field`, `t-out` and `t-call` |
| `groups`, `t-groups` | `base.group_user,!base.group_portal` |
| `t-log` | logs a value |
| `t-translation="off"`, `t-name` | accepted |

`t-esc` and `t-raw`, removed, are refused when the template compiles, as unknown directives (`t-cache`, `t-call-assets`, `t-debug`...) are.

Expressions are the Python templates use, evaluated by Crisol: literals, lists, tuples and dicts, attributes, subscripts and slices, calls with keywords, arithmetic on `int`, `float` and `Decimal`, `%` formatting (`'%05d'`, `'%.2f'`, `'%s'`), comparisons (chained), `in`, `is`, `not`/`and`/`or`, `a if c else b` and `lambda`. Builtins: `len`, `range`, `str`, `int`, `float`, `bool`, `round`, `abs`, `min`, `max`, `sum`, `any`, `all`, `list`, `enumerate`, `zip`, `repr`, `sorted`; methods of strings, lists, dicts and dates; recordsets' `filtered`, `mapped`, `sorted` (with a lambda or a field name), `ensure_one`, `ids`, `_name`, `_fields`, `display_name`. Names nobody set are `None`. Attributes starting with `__` are refused; there is no `import`, no comprehension and no way to reach the server: an expression only reads what the user may read.

Templates also get `user`, `res_company`, `lang`, `time` (`time.strftime`) and the functions `format_date`, `format_datetime`, `format_amount(amount, currency)`, `is_html_empty` and `image_data_uri`. Binary and image fields give their content in base64.

Records are read with the user's rights, a field at a time for every record of the same model met so far: the lines of a document are read one query per field, not one per line.

`t-field` formats: integers and floats with the language's separators and grouping (`res.lang`), monetary amounts with their currency (the record's `currency_id`, else its company's), dates and datetimes in the language's format and the user's timezone, selections by label, relations by name, text with its line breaks, images as `<img>`; widgets `monetary` (`display_currency`), `float` (`precision`), `integer`, `date`, `datetime`, `text`, `image`, `many2one` and `contact` (`fields`: `name`, `address`, `phone`, `mobile`, `email`, `website`, `vat`).

Compiled templates are cached for the process by database, view and language; the cache key includes a stamp of the database's views, so any change to a view, by any process, compiles again.

Errors name the template and the element: ``template `sale.report_saleorder_document`, <span t-field="doc.amount">: …``.

## Report actions

`ir.actions.report` holds: `name`, `model`, `report_type` (`qweb-html`, `qweb-pdf`, `qweb-pdf-paper-muncher`), `report_name` (the template), `group_ids`, `multi` (not in forms), `paperformat_id`, `print_report_name` (the file name, an expression with `object` and `time`), `attachment` (the name of the attachment that keeps the PDF of each record; empty keeps none), `attachment_use` (Reload from Attachment: print it again from that attachment), `binding_model_id` and `binding_type` (`report`: the Print menu of the model) and the `domain` (a JSON domain the records must match for the report to show).

```xml
<record id="action_report_saleorder" model="ir.actions.report">
    <field name="name">Quotation / Order</field>
    <field name="model">sale.order</field>
    <field name="report_type">qweb-pdf</field>
    <field name="report_name">sale.report_saleorder</field>
    <field name="print_report_name">'Quotation - %s' % object.name</field>
    <field name="binding_model_id" ref="model_sale_order"/>
</record>
```

The template receives `docs` (the records), `doc_ids`, `doc_model` and `report_type` (`html` or `pdf`):

```xml
<template id="report_saleorder">
    <t t-call="web.html_container">
        <t t-foreach="docs" t-as="o">
            <t t-call="web.external_layout">
                <t t-set="address"><div t-field="o.partner_id" t-options="{'widget': 'contact', 'fields': ['name', 'address']}"/></t>
                <div class="page"><h2 t-field="o.name"/></div>
            </t>
        </t>
    </t>
</template>
```

Printing (`ReportRenderer`, the private method `ir.actions.report.render_report`) checks that the user may `print` the records (`docs/08-permissions.md`) and belongs to one of the report's groups. For a PDF, each record is rendered and printed on its own: its layout's `div.header`, `div.article` and `div.footer` become the header, body and footer of the engine's document, with page numbers in `<span class="page"/>` and `<span class="topage"/>`; the PDFs are then joined. More than 20 records print in a job (`base.report_render_batch`, `docs/10-jobs.md`), whose file becomes an attachment of the job.

`report.paperformat` holds the formats (A0–A9, B0–B10, Letter, Legal…, custom sizes), orientation, margins in millimetres and the other fields; `base.paperformat_euro` (A4, the main company's), `base.paperformat_us` and `base.paperformat_batch_deposit`. A report uses its own paper format, else its company's, else A4.

Settings ▸ Technical ▸ Actions ▸ Reports and Settings ▸ Technical ▸ Reporting ▸ Paper Format and Reports, in developer mode.

## Layouts

`web.html_container` gives the page (`web.report_layout`: the `<head>` with the report styles); `web.external_layout` picks the company (`company` given, else the document's `company_id`, else the user's) and calls its document template (`external_report_layout_id`), Light (`web.external_layout_standard`) by default. The four designs are there, as `report.layout` records: Light, Boxed, Bold and Striped. They use the company's logo, tagline (`report_header`), details (`company_details`, else its address), footer (`report_footer`), font, primary and secondary colors and background (Blank, Demo logo, Custom image). `web.internal_layout` and `web.basic_layout` are the too. The styles are a small set of Bootstrap's helpers (`row`, `col-6`, `text-end`, `table`, `table-sm`, `mt-4`…), so the templates print as written.

They are written for the CSS Paper Muncher 0.10 prints: flex rows and columns (it has no grid and no `gap`), tables at full width (an automatic-width table breaks its pages about half way down), the header and footer as their own documents in the page margins (`--header`, `--footer`) prints them, page numbers in `span.page` and `span.topage`, `thead` repeated on each page, `break-before`/`page-break-before` and `break-inside: avoid`, and every color and image inside the HTML. Two of its limits shape them: it lets the last line or row of a page run into the bottom margin instead of moving it to the next page, so the footer's content starts 10 mm below the body; and it reads no installed font, so documents print in its own Arimo (Arial's metrics) whatever the company's font. Styles never use `>`: QWeb escapes it in `<style>`. `crates/crisol-pdf` and `modules/web/tests` print with it.

General Settings ▸ Companies ▸ Document Layout ▸ Configure Document Layout opens `base.document.layout`: the company's fields, a layout chosen among the `report.layout` records, and a preview of a sample invoice that follows every change before saving (the values are written to the company inside a savepoint that is rolled back). Continue keeps them. A new logo brings its colors (`LogoColors` samples it, leaves out transparent and light pixels and takes the most common color and the most common one far enough from it; without a second color, a darker shade of the first): the wizard's `logo_primary_color` and `logo_secondary_color` show them, `custom_colors` tells when the chosen colors differ, and then Reset to logo colors (`widget="reset_logo_colors"`) puts them back.

## The PDF engine

Crisol stays one binary and PostgreSQL. PDFs are printed by Paper Muncher, an HTML to PDF engine (`odoo/paper-muncher`, C++, LGPL-3.0) installed beside Crisol: Crisol runs the `paper-muncher` program and links nothing of it. The proposal of phase 2.8 measured five engines with the same invoice; Chromium, used first, was dropped because a separate browser service does not fit one binary and PostgreSQL.

```
crisol serve                                                    # paper-muncher on PATH, else /opt/paper-muncher/bin
crisol serve --paper-muncher-path /usr/local/bin/paper-muncher  # or CRISOL_PAPER_MUNCHER_PATH
crisol serve --pdf-engine none                                  # HTML only (CRISOL_PDF_ENGINE)
```

Each document is printed by its own process (`PaperMuncherPdfEngine`), started with `--sandboxed`: it opens no file, reaches no network and gets 1 GiB of memory at most. It asks for the body, header and footer over its pipe (`pipe:` addresses: HTTP requests written on its standard output and answered on its standard input runs it) and sends the PDF back the same way; anything else it asks for is not found, so every resource (styles, fonts, images) is inside the HTML. The header and footer print in the paper format's top and bottom margins (`--header-size`, `--footer-size`), with `<span class="page"/>` and `<span class="topage"/>` filled in. At most one process per processor prints at a time; a document gets 120 seconds and 256 MiB of PDF at most, and its process is killed past them.

On start the server says which program and version it found. Without the program it says so and keeps running: HTML reports work and PDF ones answer "No PDF engine is configured". `PdfEngine` is the seam for another engine: `qweb-pdf` reports use the configured engine, `qweb-pdf-<name>` ones require it by name (`qweb-pdf-paper-muncher`).

Paper Muncher's releases (`github.com/odoo/paper-muncher/releases`) have packages for Debian and Ubuntu, which install it in `/opt/paper-muncher`, and a generic Linux build. Crisol is tested with 0.10.0, the version of the toolchain image (`docker/toolchain/Dockerfile`, the package checked against its SHA-256), so in development `make serve` and `make test` print PDFs with nothing else to start; the CI runs the same image.

## API

- `GET /api/v1/reports?model=res.partner&ids=5` → the reports of the Print menu: `[{ "id", "xml_id", "name", "report_name", "report_type", "multi" }]`.
- `POST /api/v1/reports/print` `{ "report", "converter": "pdf" | "html", "ids": [5, 6], "download" }` → the file (the report by external identifier or `report_name`), named after `print_report_name`; `202 { "job_id" }` when a job prints the records.
- `GET /api/v1/reports/jobs/{id}` → `{ "state", "error", "ready" }`, `GET /api/v1/reports/jobs/{id}/content` → the file, for the user who printed.

## Web client

The Print menu (printer icon) of a form lists the model's reports for the record, that of a list for the selected records. A PDF downloads, an HTML report opens in a new tab; when a job prints, the client says so, asks every 2 seconds and downloads the file when it is ready. The wizard uses the widgets `selection_badge`, `color` and `iframe_wrapper` (a sandboxed frame without scripts), and `dialog_size: extra-large`.

## Email templates

`mail.template` renders through `QwebTemplateRenderer::render` (`docs/11-messaging.md`): the body is QWeb (`<t t-out="object.name"/>`, `t-att-href="ctx.get('signup_url')"`), the subject and the other texts are inline templates (`{{ object.name }}`, `{{ object.email || 'default' }}`); templates see `object`, `ctx`, `user`, `res_company`, `lang` and `time`. The body is kept as written, directives included, and the email it renders is sanitized. The restricted mode is not needed yet: only administrators may edit templates.

## Design choices

- No `qweb-text` reports yet, no Edit Layout and no Preview Document button; `report.paperformat`'s `dpi`, `disable_shrinking`, `header_line`, `header_spacing` and `css_margins` are kept, but no engine uses them.
- No colors taken from the logo in the wizard; a new logo shows in the preview once saved.
- The eight layouts and table designs (`report_tables_id`) are not there: Crisol keeps the company fields and four designs.
- The company's font shows in HTML reports and the wizard's preview where the browser has it, not in PDFs: Paper Muncher prints them in Arimo. It reads fonts given inside the HTML (`@font-face`) or over its pipe, but 0.10 spends about 150 ms per document loading them that way (`docs/benchmarks.md`), against 30 ms for a whole invoice without them, and its sandbox forbids font files.
- `t-call` of an extension `primary` template, `t-cache`, `t-call-assets` and asset bundles are not supported; styles are inside the templates.
- Expressions call no model method but those above, and no Python module but `time`.

## Tests

`crates/crisol-qweb/tests` (expressions, directives, calls, errors), `crates/crisol-pdf/tests` (arguments, the pipe and Paper Muncher printing, required in the CI), `modules/base/tests/integration/{qweb_views,qweb_rendering,paper_format,report_rendering}_test.rs` (templates in the database, formats, prefetching, actions, attachments, the batch job, with a PDF engine that records what it prints), `modules/web/tests` (layouts and the wizard, and a long invoice printed by Paper Muncher in each layout), the server's report API and the web client's specs.
