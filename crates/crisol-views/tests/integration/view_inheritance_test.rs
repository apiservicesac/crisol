use crisol_views::{ViewError, ViewInheritance, XmlDocumentParser, XmlDocumentWriter, XmlElement};

const SALE_ORDER_FORM: &str = r#"
<form string="Sales Order">
    <header><field name="state" widget="statusbar"/></header>
    <sheet>
        <group name="sale_header">
            <group name="partner_details">
                <field name="partner_id"/>
                <field name="vat"/>
            </group>
            <group name="order_details">
                <field name="date_order"/>
                <field name="payment_term_id"/>
            </group>
        </group>
    </sheet>
</form>"#;

fn parse(source: &str) -> XmlElement {
    XmlDocumentParser::parse(source).expect("valid xml")
}

fn inherit(extension: &str) -> Result<String, ViewError> {
    ViewInheritance::apply(&parse(SALE_ORDER_FORM), &parse(extension))
        .map(|arch| XmlDocumentWriter::write(&arch))
}

fn compact(source: &str) -> String {
    XmlDocumentWriter::write(&parse(source))
}

#[test]
fn xpath_after_partner_id() {
    let result = inherit(
        r#"<data><xpath expr="//field[@name='partner_id']" position="after">
            <field name="client_order_ref"/>
        </xpath></data>"#,
    )
    .expect("applied");
    assert!(result.contains(
        r#"<field name="partner_id"/><field name="client_order_ref"/><field name="vat"/>"#
    ));
}

#[test]
fn shorthand_field_after_vat_as_single_spec_root() {
    let result = inherit(
        r#"<field name="vat" position="after"><field name="l10n_pe_document_type"/></field>"#,
    )
    .expect("applied");
    assert!(result.contains(r#"<field name="vat"/><field name="l10n_pe_document_type"/></group>"#));
}

#[test]
fn shorthand_matches_every_attribute_except_position() {
    let error =
        inherit(r#"<field name="vat" widget="x" position="after"><field name="y"/></field>"#)
            .expect_err("widget does not match");
    assert_eq!(
        error,
        ViewError::TargetNotFound {
            expression: r#"<field name="vat" widget="x"/>"#.into()
        }
    );
}

#[test]
fn before_and_inside() {
    let result = inherit(
        r#"<data>
            <field name="date_order" position="before"><field name="origin"/></field>
            <group name="order_details" position="inside"><field name="team_id"/></group>
        </data>"#,
    )
    .expect("applied");
    assert!(result.contains(
        r#"<group name="order_details"><field name="origin"/><field name="date_order"/><field name="payment_term_id"/><field name="team_id"/></group>"#
    ));
}

#[test]
fn default_position_is_inside() {
    let result = inherit(
        r#"<xpath expr="//header"><button name="action_quotation_send" type="object"/></xpath>"#,
    )
    .expect("applied");
    assert!(result.contains(r#"<header><field name="state" widget="statusbar"/><button name="action_quotation_send" type="object"/></header>"#));
}

#[test]
fn replace_with_content_and_with_empty_body() {
    let result = inherit(
        r#"<data>
            <field name="payment_term_id" position="replace"><field name="payment_term_id" options="{'no_create': True}"/></field>
            <xpath expr="//field[@name='vat']" position="replace"/>
        </data>"#,
    )
    .expect("applied");
    assert!(!result.contains(r#"name="vat""#));
    assert!(
        result
            .contains(r#"<field name="payment_term_id" options="{&apos;no_create&apos;: True}"/>"#)
    );
}

#[test]
fn replace_root_swaps_the_whole_arch() {
    let result =
        inherit(r#"<xpath expr="/form" position="replace"><form string="Quotation"/></xpath>"#)
            .expect("applied");
    assert_eq!(result, r#"<form string="Quotation"/>"#);
    let error =
        inherit(r#"<xpath expr="." position="replace"><a/><b/></xpath>"#).expect_err("two roots");
    assert!(matches!(error, ViewError::InvalidSpec(_)));
}

#[test]
fn attributes_set_and_remove() {
    let result = inherit(
        r#"<field name="partner_id" position="attributes">
            <attribute name="readonly">state != 'draft'</attribute>
            <attribute name="widget">res_partner_many2one</attribute>
        </field>"#,
    )
    .expect("applied");
    assert!(result.contains(r#"<field name="partner_id" readonly="state != &apos;draft&apos;" widget="res_partner_many2one"/>"#));

    let removed =
        inherit(r#"<field name="state" position="attributes"><attribute name="widget"/></field>"#)
            .expect("applied");
    assert!(removed.contains(r#"<header><field name="state"/></header>"#));
}

#[test]
fn attributes_add_remove_with_separators() {
    let base = parse(
        r#"<form><div class="o_row  oe_title" groups="base.group_user,base.group_system"/></form>"#,
    );
    let extension = parse(
        r#"<xpath expr="//div" position="attributes">
            <attribute name="class" add="o_wide" remove="oe_title" separator=" "/>
            <attribute name="groups" add="sales_team.group_sale_manager" remove="base.group_user"/>
        </xpath>"#,
    );
    let result =
        XmlDocumentWriter::write(&ViewInheritance::apply(&base, &extension).expect("applied"));
    assert_eq!(
        result,
        r#"<form><div class="o_row o_wide" groups="base.group_system,sales_team.group_sale_manager"/></form>"#
    );
}

#[test]
fn move_relocates_an_existing_node() {
    let result = inherit(
        r#"<data>
            <xpath expr="//field[@name='partner_id']" position="before">
                <xpath expr="//field[@name='payment_term_id']" position="move"/>
            </xpath>
        </data>"#,
    )
    .expect("applied");
    assert_eq!(
        result,
        compact(
            r#"<form string="Sales Order"><header><field name="state" widget="statusbar"/></header><sheet>
                <group name="sale_header">
                    <group name="partner_details"><field name="payment_term_id"/><field name="partner_id"/><field name="vat"/></group>
                    <group name="order_details"><field name="date_order"/></group>
                </group></sheet></form>"#
        )
    );
}

#[test]
fn move_from_an_earlier_sibling_keeps_the_target() {
    let result = inherit(
        r#"<group name="order_details" position="after"><group name="partner_details" position="move"/></group>"#,
    )
    .expect("applied");
    assert!(result.contains(r#"<group name="order_details"><field name="date_order"/><field name="payment_term_id"/></group><group name="partner_details">"#));
}

#[test]
fn move_into_itself_is_rejected() {
    let error = inherit(r#"<field name="vat" position="after"><group name="partner_details" position="move"/></field>"#)
        .expect_err("cannot move ancestor");
    assert!(matches!(error, ViewError::InvalidSpec(_)));
}

#[test]
fn specs_apply_in_order() {
    let result = inherit(
        r#"<data>
            <field name="vat" position="after"><field name="ref"/></field>
            <field name="ref" position="after"><field name="lang"/></field>
        </data>"#,
    )
    .expect("applied");
    assert!(result.contains(r#"<field name="vat"/><field name="ref"/><field name="lang"/>"#));
}

#[test]
fn missing_target_reports_the_expression() {
    let error = inherit(
        r#"<xpath expr="//field[@name='missing']" position="after"><field name="x"/></xpath>"#,
    )
    .expect_err("not found");
    assert_eq!(
        error,
        ViewError::TargetNotFound {
            expression: "//field[@name='missing']".into()
        }
    );
}

#[test]
fn invalid_specs_are_rejected() {
    assert!(matches!(
        inherit(r#"<field name="vat" position="sideways"/>"#),
        Err(ViewError::InvalidSpec(_))
    ));
    assert!(matches!(
        inherit(r#"<form position="after"><a/></form>"#),
        Err(ViewError::InvalidSpec(_))
    ));
    assert!(matches!(
        inherit(r#"<xpath position="after"/>"#),
        Err(ViewError::MissingAttribute { .. })
    ));
    assert!(matches!(
        inherit(r#"<xpath expr="//field/.." position="after"/>"#),
        Err(ViewError::UnsupportedXPath { .. })
    ));
}
