use crisol_views::{DataFileParser, DataValue, SelectionOption, ViewError, XmlDocumentWriter};

#[test]
fn view_record_with_inherit_ref_and_arch() {
    let data_file = DataFileParser::parse(
        r#"<?xml version="1.0" encoding="utf-8"?>
        <crisol>
            <record id="view_order_form_inherit_pe" model="ir.ui.view">
                <field name="name">sale.order.form.inherit.pe</field>
                <field name="model">sale.order</field>
                <field name="inherit_id" ref="sale.view_order_form"/>
                <field name="priority" type="int">20</field>
                <field name="arch" type="xml">
                    <xpath expr="//field[@name='partner_id']" position="after">
                        <field name="document_type"/>
                    </xpath>
                </field>
            </record>
        </crisol>"#,
    )
    .expect("valid data file");
    assert!(data_file.models.is_empty());
    let record = &data_file.records[0];
    assert_eq!(record.xml_id, "view_order_form_inherit_pe");
    assert_eq!(record.model, "ir.ui.view");
    assert_eq!(
        record.field("name"),
        Some(&DataValue::Text("sale.order.form.inherit.pe".into()))
    );
    assert_eq!(
        record.field("inherit_id"),
        Some(&DataValue::Reference("sale.view_order_form".into()))
    );
    assert_eq!(record.field("priority"), Some(&DataValue::Integer(20)));
    let Some(DataValue::Xml(arch)) = record.field("arch") else {
        panic!("arch must be xml");
    };
    assert_eq!(
        XmlDocumentWriter::write(arch),
        r#"<xpath expr="//field[@name='partner_id']" position="after"><field name="document_type"/></xpath>"#
            .replace('\'', "&apos;")
    );
}

#[test]
fn several_arch_children_are_wrapped_in_data() {
    let data_file = DataFileParser::parse(
        r#"<crisol><record id="v" model="ir.ui.view"><field name="arch" type="xml">
            <field name="a" position="after"><field name="b"/></field>
            <field name="c" position="replace"/>
        </field></record></crisol>"#,
    )
    .expect("valid data file");
    let Some(DataValue::Xml(arch)) = data_file.records[0].field("arch") else {
        panic!("arch must be xml");
    };
    assert_eq!(arch.name, "data");
    assert_eq!(arch.child_elements().count(), 2);
}

#[test]
fn scalar_types_and_nested_data_blocks() {
    let data_file = DataFileParser::parse(
        r#"<crisol><data noupdate="1">
            <record id="tax_igv" model="account.tax">
                <field name="amount" type="float">18.0</field>
                <field name="active" type="bool">True</field>
                <field name="sequence" type="int">-1</field>
                <field name="description">IGV &amp; ISC</field>
            </record>
        </data></crisol>"#,
    )
    .expect("valid data file");
    let fields = &data_file.records[0].fields;
    assert_eq!(fields[0].value, DataValue::Float(18.0));
    assert_eq!(fields[1].value, DataValue::Boolean(true));
    assert_eq!(fields[2].value, DataValue::Integer(-1));
    assert_eq!(fields[3].value, DataValue::Text("IGV & ISC".into()));
}

#[test]
fn model_extension_with_selection_and_relations() {
    let data_file = DataFileParser::parse(
        r#"<crisol>
            <model name="lab.sample">
                <field name="name" type="char" string="Code" required="1"/>
                <field name="partner_id" type="many2one" comodel="test.partner" string="Customer"/>
                <field name="result_ids" type="one2many" comodel="lab.result" inverse="sample_id"/>
            </model>
            <model inherit="res.config.settings">
                <field name="lab_report_days" type="integer" config_parameter="lab.report_days"/>
                <field name="group_lab_review" type="boolean" implied_group="lab.group_review" group="base.group_user"/>
            </model>
            <model inherit="sale.order">
                <field name="lab_state" type="selection" string="Lab State" help="Laboratory progress">
                    <option value="pending">Pending</option>
                    <option value="done">Done</option>
                </field>
            </model>
        </crisol>"#,
    )
    .expect("valid data file");
    assert!(data_file.records.is_empty());
    let [sample, settings, sale_order] = data_file.models.as_slice() else {
        panic!("three models expected");
    };
    assert_eq!(
        settings.fields[0].settings,
        [("config_parameter".to_owned(), "lab.report_days".to_owned())]
    );
    assert_eq!(
        settings.fields[1].settings,
        [
            ("implied_group".to_owned(), "lab.group_review".to_owned()),
            ("group".to_owned(), "base.group_user".to_owned())
        ]
    );
    assert_eq!(sample.name, "lab.sample");
    assert!(!sample.is_extension);
    assert!(sample.fields[0].required);
    assert_eq!(sample.fields[1].comodel.as_deref(), Some("test.partner"));
    assert_eq!(sample.fields[2].inverse.as_deref(), Some("sample_id"));
    assert_eq!(sale_order.name, "sale.order");
    assert!(sale_order.is_extension);
    let state = &sale_order.fields[0];
    assert_eq!(state.field_type, "selection");
    assert_eq!(state.string.as_deref(), Some("Lab State"));
    assert_eq!(state.help.as_deref(), Some("Laboratory progress"));
    assert!(!state.required);
    assert_eq!(
        state.options,
        vec![
            SelectionOption {
                value: "pending".into(),
                label: "Pending".into()
            },
            SelectionOption {
                value: "done".into(),
                label: "Done".into()
            },
        ]
    );
}

#[test]
fn invalid_model_fields_are_rejected() {
    for (field, reason) in [
        (r#"<field name="a" type="string"/>"#, "unknown type"),
        (
            r#"<field name="a" type="selection"/>"#,
            "selection field needs",
        ),
        (
            r#"<field name="a" type="char"><option value="x">X</option></field>"#,
            "only selection",
        ),
        (r#"<field name="a" type="many2one"/>"#, "needs `comodel`"),
        (
            r#"<field name="a" type="char" comodel="test.partner"/>"#,
            "only relational",
        ),
        (
            r#"<field name="a" type="one2many" comodel="test.partner"/>"#,
            "needs `inverse`",
        ),
        (
            r#"<field name="a" type="char" required="yes"/>"#,
            "`required`",
        ),
    ] {
        let error = DataFileParser::parse(&format!(
            r#"<crisol><model name="x.y">{field}</model></crisol>"#
        ))
        .expect_err(field);
        let ViewError::InvalidModelField {
            model,
            field: name,
            reason: message,
        } = error
        else {
            panic!("unexpected error {error:?}");
        };
        assert_eq!((model.as_str(), name.as_str()), ("x.y", "a"));
        assert!(
            message.contains(reason),
            "{message} should mention {reason}"
        );
    }
}

#[test]
fn invalid_files_are_rejected() {
    for source in [
        "<data/>",
        r#"<crisol><menuitem id="m"/></crisol>"#,
        r#"<crisol><record model="x"/></crisol>"#,
        r#"<crisol><record id="r" model="x"><field name="a" eval="True"/></record></crisol>"#,
        r#"<crisol><record id="r" model="x"><field name="a" type="int">abc</field></record></crisol>"#,
        r#"<crisol><record id="r" model="x"><field name="a"><b/></field></record></crisol>"#,
        r#"<crisol><record id="r" model="x"><field name="a" type="xml"/></record></crisol>"#,
        r#"<crisol><model name="a" inherit="b"/></crisol>"#,
        r#"<crisol><model/></crisol>"#,
    ] {
        assert!(
            DataFileParser::parse(source).is_err(),
            "{source} should be rejected"
        );
    }
}

#[test]
fn refs_lists_many2many_identifiers() {
    let data_file = DataFileParser::parse(
        r#"<crisol><record id="user_admin" model="test.user">
            <field name="group_ids" refs="base.group_user, base.group_system"/>
        </record></crisol>"#,
    )
    .unwrap();
    assert_eq!(
        data_file.records[0].field("group_ids"),
        Some(&DataValue::References(vec![
            "base.group_user".into(),
            "base.group_system".into()
        ]))
    );
}

#[test]
fn noupdate_comes_from_the_root_or_a_data_element() {
    let data_file = DataFileParser::parse(
        r#"<crisol>
            <record id="a" model="m"/>
            <data noupdate="1">
                <record id="b" model="m"/>
                <data><record id="c" model="m"/></data>
            </data>
        </crisol>"#,
    )
    .expect("valid data file");
    let flags: Vec<bool> = data_file
        .records
        .iter()
        .map(|record| record.noupdate)
        .collect();
    assert_eq!(flags, [false, true, true]);
    let all =
        DataFileParser::parse(r#"<crisol noupdate="True"><record id="a" model="m"/></crisol>"#)
            .expect("valid data file");
    assert!(all.records[0].noupdate);
}

#[test]
fn templates_become_qweb_views_keeping_their_whitespace() {
    let data_file = DataFileParser::parse(
        r#"<crisol>
            <template id="report_partner" name="Partner Report" priority="20">
                <div class="page">
                    <span t-field="doc.name"/> <span t-field="doc.city"/>
                </div>
            </template>
            <record id="report_partner_record" model="ir.ui.view">
                <field name="name">Partner Record</field>
                <field name="arch" type="xml">
                    <t t-name="report_partner_record"><b>a</b> <i>b</i></t>
                </field>
            </record>
        </crisol>"#,
    )
    .expect("valid data file");
    let template = &data_file.records[0];
    assert_eq!(template.model, "ir.ui.view");
    assert_eq!(
        template.field("name"),
        Some(&DataValue::Text("Partner Report".into()))
    );
    assert_eq!(template.field("priority"), Some(&DataValue::Integer(20)));
    let Some(DataValue::Xml(arch)) = template.field("arch") else {
        panic!("arch must be xml");
    };
    let written = XmlDocumentWriter::write(arch);
    assert!(
        written.starts_with(r#"<t t-name="report_partner">"#),
        "{written}"
    );
    assert!(
        written.contains(r#"<span t-field="doc.name"/> <span t-field="doc.city"/>"#),
        "{written}"
    );
    let Some(DataValue::Xml(arch)) = data_file.records[1].field("arch") else {
        panic!("arch must be xml");
    };
    assert_eq!(
        XmlDocumentWriter::write(arch),
        r#"<t t-name="report_partner_record"><b>a</b> <i>b</i></t>"#
    );
}

#[test]
fn template_extensions_keep_their_specs_in_data() {
    let data_file = DataFileParser::parse(
        r#"<crisol>
            <template id="report_partner_extra" inherit_id="base.report_partner" active="False">
                <xpath expr="//div[hasclass('page')]" position="inside">
                    <p>Extra</p>
                </xpath>
            </template>
        </crisol>"#,
    )
    .expect("valid data file");
    let template = &data_file.records[0];
    assert_eq!(
        template.field("inherit_id"),
        Some(&DataValue::Reference("base.report_partner".into()))
    );
    assert_eq!(template.field("active"), Some(&DataValue::Boolean(false)));
    let Some(DataValue::Xml(arch)) = template.field("arch") else {
        panic!("arch must be xml");
    };
    assert_eq!(arch.name, "data");
    assert_eq!(arch.child_elements().count(), 1);
}

#[test]
fn unknown_template_attributes_are_refused() {
    let error = DataFileParser::parse(
        r#"<crisol><template id="t" customize_show="True"><div/></template></crisol>"#,
    )
    .unwrap_err();
    assert!(matches!(error, ViewError::InvalidDataFile(_)), "{error}");
}

#[test]
fn an_imported_root_is_read_like_the_crisol_root() {
    let imported = DataFileParser::parse(
        r#"<odoo><record id="r" model="test.tag"><field name="name">A</field></record></odoo>"#,
    )
    .expect("an imported data file");
    assert_eq!(imported.records.len(), 1);
    let error = DataFileParser::parse(r#"<data><record id="r" model="x"/></data>"#).unwrap_err();
    assert!(error.to_string().contains("<crisol>"), "{error}");
}
