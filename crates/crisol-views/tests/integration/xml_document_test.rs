use crisol_views::{ViewError, XmlDocumentParser, XmlDocumentWriter, XmlNode};

#[test]
fn parses_nested_elements_with_ordered_attributes() {
    let form = XmlDocumentParser::parse(
        r#"<?xml version="1.0"?>
        <!-- sale order -->
        <form string="Sales Order" create="false">
            <sheet>
                <field name="partner_id" widget="test_partner_many2one"/>
            </sheet>
        </form>"#,
    )
    .expect("valid xml");
    assert_eq!(form.name, "form");
    let names: Vec<_> = form
        .attributes
        .iter()
        .map(|attribute| attribute.name.as_str())
        .collect();
    assert_eq!(names, ["string", "create"]);
    assert_eq!(form.children.len(), 1);
    let field = form.element_at(&[0, 0]).expect("field");
    assert_eq!(field.attribute("widget"), Some("test_partner_many2one"));
}

#[test]
fn drops_comments_processing_instructions_and_blank_text() {
    let root = XmlDocumentParser::parse("<a>\n  <!-- note -->\n  <?pi x?>\n  <b/>\n</a>")
        .expect("valid xml");
    assert_eq!(XmlDocumentWriter::write(&root), "<a><b/></a>");
}

#[test]
fn unescapes_entities_and_keeps_mixed_text() {
    let root = XmlDocumentParser::parse(
        r#"<p title="a &amp; b &quot;c&quot;">Fish &amp; chips &#x41;&#66; <b>now</b> &lt;ok&gt;</p>"#,
    )
    .expect("valid xml");
    assert_eq!(root.attribute("title"), Some(r#"a & b "c""#));
    assert_eq!(root.children[0], XmlNode::Text("Fish & chips AB ".into()));
    assert_eq!(root.children[2], XmlNode::Text(" <ok>".into()));
}

#[test]
fn reads_cdata_as_text() {
    let root = XmlDocumentParser::parse("<script><![CDATA[a < b]]></script>").expect("valid xml");
    assert_eq!(root.text(), "a < b");
}

#[test]
fn writer_escapes_and_is_compact() {
    let source = r#"<field name="state" invisible="state == 'draft'">a &lt; b &amp; "c"</field>"#;
    let written = XmlDocumentWriter::write(&XmlDocumentParser::parse(source).expect("valid xml"));
    assert_eq!(
        written,
        r#"<field name="state" invisible="state == &apos;draft&apos;">a &lt; b &amp; "c"</field>"#
    );
    assert_eq!(
        XmlDocumentParser::parse(&written),
        XmlDocumentParser::parse(source)
    );
}

#[test]
fn writer_round_trip_is_stable() {
    let source = r#"<form><sheet><group><field name="a"/><field name="b"/></group></sheet><div class="x">Hi</div></form>"#;
    let parsed = XmlDocumentParser::parse(source).expect("valid xml");
    assert_eq!(XmlDocumentWriter::write(&parsed), source);
}

#[test]
fn rejects_malformed_documents() {
    for source in [
        "<a><b></a>",
        "<a>",
        "",
        "<a/><b/>",
        "text<a/>",
        "<a>&unknown;</a>",
    ] {
        assert!(
            matches!(
                XmlDocumentParser::parse(source),
                Err(ViewError::InvalidXml(_))
            ),
            "{source} should be rejected"
        );
    }
}
