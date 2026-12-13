use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_loader::{
    AccessFileImporter, AccessFileReader, DataFileLoader, ImportedDomain, ImportedDomainTranslator,
    LoadedIdentifiers, PermissionImportReport,
};
use crisol_module_base::BaseModule;
use crisol_orm::{ModuleDataFile, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;

const ACCESS_CSV: &str =
    "id,name,model_id:id,group_id:id,perm_read,perm_write,perm_create,perm_unlink
access_partner_user,res.partner user,base.model_res_partner,base.group_user,1,1,1,0
access_country_everyone,res.country everyone,model_res_country,,1,0,0,0
access_unknown,unknown,model_no_such_model,base.group_user,1,0,0,0
";

const RULES_XML: &str = r#"<?xml version="1.0"?>
<crisol>
    <record id="rule_partner_own" model="ir.rule">
        <field name="name">Own or company partners</field>
        <field name="model_id" ref="base.model_res_partner"/>
        <field name="domain_force">['|', ('create_uid', '=', user.id), ('company_id', 'in', company_ids)]</field>
        <field name="groups" eval="[(4, ref('base.group_user'))]"/>
        <field name="perm_create" eval="False"/>
        <field name="perm_unlink" eval="False"/>
    </record>
    <record id="rule_partner_named" model="ir.rule">
        <field name="name">Named partners only</field>
        <field name="model_id" ref="base.model_res_partner"/>
        <field name="domain_force">[('name', '!=', False)]</field>
    </record>
    <record id="rule_untranslatable" model="ir.rule">
        <field name="name">Today only</field>
        <field name="model_id" ref="base.model_res_partner"/>
        <field name="domain_force">[('create_date', '>', context_today())]</field>
    </record>
    <record id="access_state_follows_country" model="ir.access">
        <field name="name">States follow their country</field>
        <field name="model_id" ref="base.model_res_country_state"/>
        <field name="group_id" ref="base.group_user"/>
        <field name="operation">r</field>
        <field name="domain">[('country_id', 'access', 'read')]</field>
    </record>
    <record id="sequence_kept" model="ir.sequence">
        <field name="name">Kept</field>
        <field name="code">kept</field>
    </record>
</crisol>
"#;

#[test]
fn python_domains_become_json_domains() {
    assert_eq!(
        ImportedDomainTranslator::translate(
            "['|', ('user_id', '=', user.id), ('company_id', 'in', company_ids)]"
        ),
        Ok(ImportedDomain::Records(Some(
            json!([
                "|",
                ["user_id", "=", "${user_id}"],
                ["company_id", "in", "${company_ids}"]
            ])
            .to_string()
        )))
    );
    assert_eq!(
        ImportedDomainTranslator::translate("[(1, '=', 1)]"),
        Ok(ImportedDomain::Records(None))
    );
    assert_eq!(
        ImportedDomainTranslator::translate("[('res_id', 'access', 'read')]"),
        Ok(ImportedDomain::Related("res_id".to_owned()))
    );
    assert_eq!(
        ImportedDomainTranslator::translate(
            "[(\"state\", \"not in\", (\"draft\", \"cancel\")), ('active', '=', True)]"
        ),
        Ok(ImportedDomain::Records(Some(
            json!([
                ["state", "not in", ["draft", "cancel"]],
                ["active", "=", true]
            ])
            .to_string()
        )))
    );
    assert!(ImportedDomainTranslator::translate("[('date', '<', time.time())]").is_err());
}

#[tokio::test]
async fn access_rows_rules_and_ir_access_become_permissions() {
    let database = TestDatabase::with_modules("permission_import", &[&BaseModule]).await;
    let mut environment = database.environment().await;

    let permissions =
        AccessFileReader::read_csv("security/ir.model.access.csv", ACCESS_CSV).unwrap();
    let mut report = PermissionImportReport::default();
    AccessFileImporter::import(
        &mut environment,
        "imported_sales",
        &permissions,
        &mut report,
    )
    .await
    .unwrap();
    assert_eq!((report.created, report.skipped), (2, 1));
    let (created, _) = DataFileLoader::load(
        &mut environment,
        "imported_sales",
        &ModuleDataFile::new("security/rules.xml", RULES_XML),
        &mut LoadedIdentifiers::new(),
    )
    .await
    .unwrap();
    assert_eq!(created, 5, "four permissions and the sequence");

    let grant = |values: &[FieldValues], name: &str| {
        values
            .iter()
            .find(|row| row.get("name").and_then(Value::as_text) == Some(name))
            .cloned()
            .unwrap_or_else(|| panic!("no permission {name}"))
    };
    let text = |row: &FieldValues, field: &str| {
        row.get(field)
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned()
    };
    let rows = environment
        .search_read(
            "crisol.grant",
            &Domain::condition(
                AccessFileImporter::IMPORTED_FROM,
                DomainOperator::NotEqual,
                json!(false),
            ),
            &[
                "name",
                "effect",
                "operations",
                "domain",
                "scope",
                "related_field",
                "active",
                "group_id",
                "imported_from",
                "note",
            ],
            &SearchOptions::new().include_archived(),
        )
        .await
        .unwrap();
    let access = grant(&rows, "res.partner user");
    assert_eq!(
        text(&access, "operations"),
        "create,import",
        "the rule took read and write"
    );
    let own = grant(&rows, "Own or company partners");
    assert_eq!(
        (text(&own, "effect"), text(&own, "operations")),
        ("allow".to_owned(), "archive,read,write".to_owned())
    );
    assert!(text(&own, "domain").contains("${user_id}"));
    let everyone = grant(&rows, "res.country everyone");
    assert_eq!(everyone.get("group_id"), Some(&Value::Null));
    let named = grant(&rows, "Named partners only");
    assert_eq!(text(&named, "effect"), "restrict");
    assert_eq!(text(&access, "imported_from"), "model_access");
    assert_eq!(text(&own, "imported_from"), "record_rule");
    let untranslatable = grant(&rows, "Today only");
    assert_eq!(untranslatable.get("active"), Some(&Value::Boolean(false)));
    assert!(text(&untranslatable, "note").starts_with("Inactive: "));
    let states = grant(&rows, "States follow their country");
    assert_eq!(
        (
            text(&states, "scope"),
            text(&states, "related_field"),
            text(&states, "operations")
        ),
        (
            "related".to_owned(),
            "country_id".to_owned(),
            "read".to_owned()
        )
    );
}
