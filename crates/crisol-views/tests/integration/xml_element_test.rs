use crisol_views::{XmlAttribute, XmlDocumentParser, XmlElement, XmlNode};

fn sample() -> XmlElement {
    XmlDocumentParser::parse(r#"<form string="Order"><sheet><field name="partner_id"/>text<field name="date"/></sheet></form>"#)
        .expect("valid xml")
}

#[test]
fn attribute_reads_existing_and_missing_values() {
    let form = sample();
    assert_eq!(form.attribute("string"), Some("Order"));
    assert_eq!(form.attribute("create"), None);
}

#[test]
fn set_attribute_replaces_in_place_and_appends_new_ones() {
    let mut element = XmlElement::new("field");
    element.set_attribute("name", "state");
    element.set_attribute("readonly", "1");
    element.set_attribute("name", "stage_id");
    assert_eq!(
        element.attributes,
        vec![
            XmlAttribute::new("name", "stage_id"),
            XmlAttribute::new("readonly", "1")
        ]
    );
}

#[test]
fn remove_attribute_returns_the_old_value() {
    let mut form = sample();
    assert_eq!(form.remove_attribute("string"), Some("Order".to_string()));
    assert_eq!(form.remove_attribute("string"), None);
    assert!(form.attributes.is_empty());
}

#[test]
fn child_elements_skip_text_nodes() {
    let form = sample();
    let sheet = form.child_elements().next().expect("sheet");
    let names: Vec<_> = sheet
        .child_elements()
        .filter_map(|field| field.attribute("name"))
        .collect();
    assert_eq!(names, ["partner_id", "date"]);
    assert_eq!(sheet.text(), "text");
}

#[test]
fn element_paths_follow_document_order() {
    let form = sample();
    assert_eq!(
        form.element_paths(),
        vec![vec![], vec![0], vec![0, 0], vec![0, 2]]
    );
    assert_eq!(
        form.element_at(&[0, 2])
            .and_then(|field| field.attribute("name")),
        Some("date")
    );
    assert_eq!(form.element_at(&[0, 1]), None);
}

#[test]
fn remove_element_detaches_elements_only() {
    let mut form = sample();
    assert_eq!(form.remove_element(&[0, 1]), None);
    let removed = form.remove_element(&[0, 0]).expect("partner_id");
    assert_eq!(removed.attribute("name"), Some("partner_id"));
    assert_eq!(form.remove_element(&[]), None);
    let sheet = form.element_at(&[0]).expect("sheet");
    assert!(matches!(sheet.children.first(), Some(XmlNode::Text(text)) if text == "text"));
}
