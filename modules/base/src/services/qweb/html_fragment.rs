use crisol_views::{XmlAttribute, XmlDocumentParser, XmlElement, XmlNode};
use scraper::{ElementRef, Html, Node};

/// An HTML fragment (the body of an email template) as the arch of a QWeb
/// template: read as XML when it is well-formed, which keeps `<t ... />`
/// self-closed, else as HTML, as browsers read it.
pub struct HtmlFragment;

impl HtmlFragment {
    pub const ROOT: &'static str = "t";

    pub fn parse(html: &str) -> XmlElement {
        if let Ok(root) = XmlDocumentParser::parse_keeping_whitespace(&format!("<t>{html}</t>")) {
            return root;
        }
        let document = Html::parse_fragment(html);
        let mut root = XmlElement::new(Self::ROOT);
        root.children = Self::children(document.root_element());
        root
    }

    fn children(element: ElementRef) -> Vec<XmlNode> {
        element
            .children()
            .filter_map(|child| match child.value() {
                Node::Text(text) => Some(XmlNode::Text(text.to_string())),
                Node::Element(_) => ElementRef::wrap(child).map(|child| {
                    let mut converted = XmlElement::new(child.value().name());
                    converted.attributes = child
                        .value()
                        .attrs()
                        .map(|(name, value)| XmlAttribute::new(name, value))
                        .collect();
                    converted.children = Self::children(child);
                    XmlNode::Element(converted)
                }),
                _ => None,
            })
            .collect()
    }
}
