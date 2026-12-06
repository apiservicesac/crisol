use crisol_views::{ArchTerms, XmlDocumentParser, XmlDocumentWriter};

const FORM: &str = r#"<form string="Contact"><sheet><h1><field name="name" placeholder="Name"/></h1><div class="note">Fill the <b>address</b> &amp; save</div><group string=" Address "><field name="city" invisible="not street"/><script>var x = "Hidden";</script></group><xpath expr="//field" position="attributes"><attribute name="string">Town</attribute><attribute name="invisible">1</attribute></xpath><span t-esc="name">Dynamic</span></sheet></form>"#;

#[test]
fn terms_are_texts_with_their_inline_markup_and_labels() {
    let arch = XmlDocumentParser::parse(FORM).unwrap();
    assert_eq!(
        ArchTerms::extract(&arch),
        [
            "Name",
            "Fill the <b>address</b> &amp; save",
            "Address",
            "Town",
            "Dynamic",
            "Contact"
        ]
    );
}

#[test]
fn translation_keeps_the_structure_and_skips_bad_xml() {
    let arch = XmlDocumentParser::parse(FORM).unwrap();
    let translated = ArchTerms::translate(&arch, &mut |term: &str| match term {
        "Contact" => Some("Contacto".to_owned()),
        "Name" => Some("Nombre".to_owned()),
        "Fill the <b>address</b> &amp; save" => {
            Some("Complete la <b>dirección</b> y guarde".to_owned())
        }
        "Address" => Some("Dirección".to_owned()),
        "Town" => Some("Ciudad".to_owned()),
        "Dynamic" => Some("<b>broken".to_owned()),
        _ => None,
    });
    let written = XmlDocumentWriter::write(&translated);
    assert!(
        written.starts_with(
            r#"<form string="Contacto"><sheet><h1><field name="name" placeholder="Nombre"/></h1>"#
        ),
        "{written}"
    );
    assert!(written.contains(r#"<div class="note">Complete la <b>dirección</b> y guarde</div>"#));
    assert!(written.contains(r#"<group string="Dirección">"#));
    assert!(written.contains(r#"<attribute name="string">Ciudad</attribute>"#));
    assert!(written.contains("var x = \"Hidden\";"));
    assert!(
        written.contains("<span t-esc=\"name\">Dynamic</span>"),
        "{written}"
    );
    assert_eq!(
        ArchTerms::extract(&translated).len(),
        ArchTerms::extract(&arch).len()
    );
}
