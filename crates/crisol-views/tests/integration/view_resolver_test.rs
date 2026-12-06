use crisol_views::{ViewDefinition, ViewError, ViewResolver, XmlDocumentParser, XmlDocumentWriter};

fn view(
    xml_id: &str,
    inherit_id: Option<&str>,
    priority: i32,
    load_order: usize,
    arch: &str,
) -> ViewDefinition {
    ViewDefinition {
        xml_id: xml_id.into(),
        model: "sale.order".into(),
        inherit_id: inherit_id.map(str::to_string),
        priority,
        load_order,
        arch: XmlDocumentParser::parse(arch).expect("valid xml"),
    }
}

fn resolved(resolver: &ViewResolver, xml_id: &str) -> String {
    XmlDocumentWriter::write(&resolver.resolve(xml_id).expect("resolved"))
}

fn sale_views() -> Vec<ViewDefinition> {
    vec![
        view(
            "sale.view_order_form",
            None,
            16,
            0,
            r#"<form><field name="partner_id"/></form>"#,
        ),
        view(
            "sale_stock.view_order_form_inherit",
            Some("sale.view_order_form"),
            16,
            2,
            r#"<field name="partner_id" position="after"><field name="warehouse_id"/></field>"#,
        ),
        view(
            "l10n_pe.view_order_form",
            Some("sale.view_order_form"),
            10,
            3,
            r#"<field name="partner_id" position="after"><field name="l10n_pe_document_type"/></field>"#,
        ),
        view(
            "sale_margin.view_order_form",
            Some("sale.view_order_form"),
            16,
            1,
            r#"<field name="partner_id" position="after"><field name="margin"/></field>"#,
        ),
        view(
            "sale_stock_extra.view_order_form",
            Some("sale_stock.view_order_form_inherit"),
            99,
            4,
            r#"<field name="warehouse_id" position="after"><field name="incoterm"/></field>"#,
        ),
    ]
}

#[test]
fn extensions_apply_by_priority_then_load_order_depth_first() {
    let resolver = ViewResolver::new(sale_views());
    // l10n_pe (priority 10), sale_margin (16, load 1), sale_stock (16, load 2)
    // immediately followed by its own extension.
    assert_eq!(
        resolved(&resolver, "sale.view_order_form"),
        r#"<form><field name="partner_id"/><field name="warehouse_id"/><field name="incoterm"/><field name="margin"/><field name="l10n_pe_document_type"/></form>"#
    );
}

#[test]
fn resolving_an_extension_returns_the_combined_root() {
    let resolver = ViewResolver::new(sale_views());
    assert_eq!(
        resolved(&resolver, "sale_stock_extra.view_order_form"),
        resolved(&resolver, "sale.view_order_form")
    );
}

#[test]
fn unrelated_views_are_ignored() {
    let mut views = sale_views();
    views.push(view("purchase.view_form", None, 16, 5, "<form/>"));
    views.push(view(
        "purchase_extra.view_form",
        Some("purchase.view_form"),
        16,
        6,
        r#"<form position="inside"><field name="x"/></form>"#,
    ));
    let resolver = ViewResolver::new(views);
    assert_eq!(
        resolved(&resolver, "purchase.view_form"),
        r#"<form><field name="x"/></form>"#
    );
    assert!(!resolved(&resolver, "sale.view_order_form").contains(r#"name="x""#));
}

#[test]
fn unknown_views_are_reported() {
    let resolver = ViewResolver::new(vec![view("a.child", Some("a.missing"), 16, 0, "<data/>")]);
    assert_eq!(
        resolver.resolve("a.nothing"),
        Err(ViewError::UnknownView {
            xml_id: "a.nothing".into()
        })
    );
    assert_eq!(
        resolver.resolve("a.child"),
        Err(ViewError::UnknownView {
            xml_id: "a.missing".into()
        })
    );
}

#[test]
fn cycles_are_detected() {
    let resolver = ViewResolver::new(vec![
        view("a.first", Some("a.second"), 16, 0, "<data/>"),
        view("a.second", Some("a.first"), 16, 1, "<data/>"),
    ]);
    assert!(matches!(
        resolver.resolve("a.first"),
        Err(ViewError::InheritanceCycle { .. })
    ));
}

#[test]
fn failing_extension_is_named() {
    let mut views = sale_views();
    views.push(view(
        "broken.view",
        Some("sale.view_order_form"),
        1,
        9,
        r#"<field name="nope" position="after"><field name="x"/></field>"#,
    ));
    let error = ViewResolver::new(views)
        .resolve("sale.view_order_form")
        .expect_err("broken");
    let ViewError::Extension { xml_id, source } = error else {
        panic!("unexpected error {error:?}");
    };
    assert_eq!(xml_id, "broken.view");
    assert!(matches!(*source, ViewError::TargetNotFound { .. }));
}
