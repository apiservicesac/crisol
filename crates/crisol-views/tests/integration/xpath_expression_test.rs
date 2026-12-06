use crisol_views::{ViewError, XPathExpression, XmlDocumentParser, XmlElement};

fn order_form() -> XmlElement {
    XmlDocumentParser::parse(
        r#"<form>
            <header><button name="action_confirm" class="btn-primary oe_highlight" type="object"/></header>
            <sheet>
                <group name="partner">
                    <field name="partner_id"/>
                    <field name="partner_invoice_id" groups="account.group_delivery_invoice_address"/>
                </group>
                <group name="dates">
                    <field name="date_order"/>
                    <field name="validity_date"/>
                </group>
                <notebook>
                    <page name="order_lines"><field name="order_line"/></page>
                </notebook>
            </sheet>
        </form>"#,
    )
    .expect("valid xml")
}

fn first(expression: &str) -> Option<Vec<usize>> {
    XPathExpression::parse(expression)
        .expect("supported xpath")
        .evaluate_first(&order_form())
}

fn name_at(path: &[usize]) -> String {
    order_form()
        .element_at(path)
        .and_then(|element| element.attribute("name").map(str::to_string))
        .unwrap_or_default()
}

#[test]
fn descendant_with_attribute_predicate() {
    let path = first("//field[@name='partner_id']").expect("found");
    assert_eq!(path, vec![1, 0, 0]);
    assert_eq!(name_at(&path), "partner_id");
}

#[test]
fn double_quoted_values_are_accepted() {
    assert_eq!(first(r#"//field[@name="date_order"]"#), Some(vec![1, 1, 0]));
}

#[test]
fn absolute_child_path() {
    assert_eq!(first("/form/sheet/group[@name='dates']"), Some(vec![1, 1]));
    assert_eq!(first("/sheet"), None);
}

#[test]
fn relative_path_starts_at_the_root_element() {
    assert_eq!(first("sheet/notebook/page"), Some(vec![1, 2, 0]));
    assert_eq!(first("."), Some(vec![]));
    assert_eq!(first(".//page/field"), Some(vec![1, 2, 0, 0]));
}

#[test]
fn wildcard_and_positions_count_per_parent() {
    assert_eq!(first("//group/*[2]"), Some(vec![1, 0, 1]));
    let all = XPathExpression::parse("//group/field[2]")
        .expect("supported xpath")
        .evaluate(&order_form());
    assert_eq!(all, vec![vec![1, 0, 1], vec![1, 1, 1]]);
    assert_eq!(first("//sheet/group[2]/field[1]"), Some(vec![1, 1, 0]));
}

#[test]
fn attribute_existence_and_conjunction() {
    assert_eq!(first("//field[@groups]"), Some(vec![1, 0, 1]));
    assert_eq!(
        first("//button[@name='action_confirm' and @type='object']"),
        Some(vec![0, 0])
    );
    assert_eq!(
        first("//button[@name='action_confirm' and @type='action']"),
        None
    );
}

#[test]
fn hasclass_requires_every_class() {
    assert_eq!(
        first("//button[hasclass('oe_highlight')]"),
        Some(vec![0, 0])
    );
    assert_eq!(
        first("//button[hasclass('btn-primary', 'oe_highlight')]"),
        Some(vec![0, 0])
    );
    assert_eq!(first("//button[hasclass('btn-secondary')]"), None);
}

#[test]
fn descendant_from_document_includes_the_root() {
    assert_eq!(first("//form"), Some(vec![]));
}

#[test]
fn unsupported_syntax_is_rejected() {
    for expression in [
        "//field/..",
        "//field[contains(@name, 'x')]",
        "//field/text()",
        "//field[0]",
        "//field[@name!='x']",
        "//field[@name='x'",
        "ancestor::form",
        "",
    ] {
        assert!(
            matches!(
                XPathExpression::parse(expression),
                Err(ViewError::UnsupportedXPath { .. })
            ),
            "{expression} should be rejected"
        );
    }
}
