use crisol_loader::{DataFileLoader, LoadedIdentifiers};
use crisol_module_base::BaseModule;
use crisol_module_base::services::{QwebRendering, XmlReferences};
use crisol_module_web::WebModule;
use crisol_orm::{Environment, ModuleDataFile};
use crisol_qweb::{QwebRecords, QwebScope, QwebValue};
use crisol_testkit::TestDatabase;

/// A database with `web` installed, a test report of contacts and a long
/// test invoice (`web.test_invoice`).
pub(crate) struct WebFixture {
    pub database: TestDatabase,
}

impl WebFixture {
    pub(crate) const DOCUMENT: &'static str = r#"<odoo>
        <template id="test_partner_document">
            <t t-call="web.html_container">
                <t t-foreach="docs" t-as="o">
                    <t t-call="web.external_layout">
                        <t t-set="address"><address t-field="o.name"/></t>
                        <div class="page"><h2 class="o_document_title" t-field="o.name"/></div>
                    </t>
                </t>
            </t>
        </template>
        <template id="test_invoice_document">
            <t t-call="web.html_container">
                <t t-foreach="docs" t-as="o">
                    <t t-call="web.external_layout">
                        <t t-set="address"><address><strong t-field="o.name"/><br/>Av. Arequipa 1234<br/>Lima 15046<br/>Peru</address></t>
                        <t t-set="information_block"><div class="small text-muted">Delivery address</div><div>Calle Real 456, Arequipa</div></t>
                        <div class="page">
                            <h2 class="o_document_title">Invoice INV/2026/00042</h2>
                            <div class="row mb-4">
                                <div class="col-3"><strong>Invoice Date</strong><div>12/07/2026</div></div>
                                <div class="col-3"><strong>Due Date</strong><div>01/06/2027</div></div>
                                <div class="col-3"><strong>Reference</strong><div>SO0042</div></div>
                            </div>
                            <table class="table table-sm">
                                <thead><tr><th>Description</th><th class="text-end">Quantity</th><th class="text-end">Unit Price</th><th class="text-end">Amount</th></tr></thead>
                                <tbody>
                                    <tr t-foreach="range(1, 61)" t-as="line">
                                        <td>Product line <t t-out="line"/></td>
                                        <td class="text-end" t-out="line % 7 + 1"/>
                                        <td class="text-end text-nowrap" t-out="'S/ %.2f' % (12.5 * line)"/>
                                        <td class="text-end text-nowrap" t-out="'S/ %.2f' % (12.5 * line * (line % 7 + 1))"/>
                                    </tr>
                                </tbody>
                            </table>
                            <div class="row">
                                <div class="col-5 ms-auto">
                                    <table class="table table-sm">
                                        <tr><td>Untaxed Amount</td><td class="text-end">S/ 102850.00</td></tr>
                                        <tr><td>Tax 18%</td><td class="text-end">S/ 18513.00</td></tr>
                                        <tr class="o_total"><td>Total</td><td class="text-end">S/ 121363.00</td></tr>
                                    </table>
                                </div>
                            </div>
                            <p class="small text-muted" style="page-break-before: always;">Payment terms: 30 days.</p>
                        </div>
                    </t>
                </t>
            </t>
        </template>
        <record id="test_invoice" model="ir.actions.report">
            <field name="name">Test Invoice</field>
            <field name="model">res.partner</field>
            <field name="report_type">qweb-pdf</field>
            <field name="report_name">web.test_invoice_document</field>
        </record>
    </odoo>"#;
    /// Lines of the test invoice.
    pub(crate) const INVOICE_LINES: u32 = 60;

    pub(crate) async fn create(label: &str) -> Self {
        let database = TestDatabase::installed_from_template(
            "web",
            label,
            &[&BaseModule, &WebModule],
            &["web"],
        )
        .await;
        Self { database }
    }

    pub(crate) async fn environment(&self) -> Environment {
        let mut environment = self
            .database
            .environment()
            .await
            .with_companies(vec![1])
            .with_company(1);
        let file = ModuleDataFile::new("views/test_document.xml", Self::DOCUMENT);
        DataFileLoader::load(
            &mut environment,
            "web",
            &file,
            &mut LoadedIdentifiers::new(),
        )
        .await
        .unwrap();
        environment
    }

    pub(crate) async fn reference(environment: &mut Environment, xml_id: &str) -> i64 {
        XmlReferences::record_id(environment, xml_id).await.unwrap()
    }

    pub(crate) async fn print(environment: &mut Environment, partner_id: i64) -> String {
        let docs = QwebRecords::new("res.partner", vec![partner_id]);
        let scope = QwebScope::new()
            .with("docs", QwebValue::Records(docs.clone()))
            .with("report_type", QwebValue::from("pdf"));
        QwebRendering::render(environment, "web.test_partner_document", scope, &[docs])
            .await
            .unwrap()
    }
}
