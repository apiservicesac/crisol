use crisol_loader::{DataFileLoader, LoadedIdentifiers};
use crisol_module_base::BaseModule;
use crisol_module_base::services::{QwebRendering, XmlReferences};
use crisol_module_web::WebModule;
use crisol_orm::{Environment, ModuleDataFile};
use crisol_qweb::{QwebRecords, QwebScope, QwebValue};
use crisol_testkit::TestDatabase;

/// A database with `web` installed and a test report of contacts.
pub struct WebFixture {
    pub database: TestDatabase,
}

impl WebFixture {
    pub const DOCUMENT: &'static str = r#"<odoo>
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
    </odoo>"#;

    pub async fn create(label: &str) -> Self {
        let database = TestDatabase::installed_from_template(
            "web",
            label,
            &[&BaseModule, &WebModule],
            &["web"],
        )
        .await;
        Self { database }
    }

    pub async fn environment(&self) -> Environment {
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

    pub async fn reference(environment: &mut Environment, xml_id: &str) -> i64 {
        XmlReferences::record_id(environment, xml_id).await.unwrap()
    }

    pub async fn print(environment: &mut Environment, partner_id: i64) -> String {
        let docs = QwebRecords::new("res.partner", vec![partner_id]);
        let scope = QwebScope::new()
            .with("docs", QwebValue::Records(docs.clone()))
            .with("report_type", QwebValue::from("pdf"));
        QwebRendering::render(environment, "web.test_partner_document", scope, &[docs])
            .await
            .unwrap()
    }
}
