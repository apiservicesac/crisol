use crate::{XmlDocumentParser, XmlDocumentWriter, XmlElement, XmlNode};

/// The translatable terms of an XML value (view architectures), like
/// Odoo's `xml_translate`: each run of text, together with the inline
/// elements inside it (`<span>`, `<b>`, ...), is one term written as XML;
/// each translatable attribute (`string`, `help`, `placeholder`, ...) is
/// another. Translating replaces the terms and keeps the structure.
pub struct ArchTerms;

impl ArchTerms {
    pub(crate) const TRANSLATED_ATTRIBUTES: [&'static str; 20] = [
        "string",
        "add-label",
        "help",
        "sum",
        "avg",
        "confirm",
        "placeholder",
        "alt",
        "title",
        "aria-label",
        "aria-keyshortcuts",
        "aria-placeholder",
        "aria-roledescription",
        "aria-valuetext",
        "value_label",
        "data-tooltip",
        "label",
        "confirm-label",
        "confirm-title",
        "cancel-label",
    ];
    /// Attributes named `<name>.translate` are translated too.
    pub const TRANSLATE_SUFFIX: &'static str = ".translate";
    /// Elements that stay inside the term of the text around them.
    pub(crate) const INLINE_ELEMENTS: [&'static str; 37] = [
        "abbr", "b", "bdi", "bdo", "br", "cite", "code", "data", "del", "dfn", "em", "font", "i",
        "ins", "kbd", "keygen", "mark", "math", "meter", "output", "progress", "q", "ruby", "s",
        "samp", "small", "span", "strong", "sub", "sup", "time", "u", "var", "wbr", "text",
        "select", "option",
    ];
    /// Elements whose content is never translated.
    pub(crate) const SKIPPED_ELEMENTS: [&'static str; 3] = ["script", "style", "title"];
    /// `<attribute name="string">Label</attribute>` of view extensions.
    pub(crate) const ATTRIBUTE_ELEMENT: &'static str = "attribute";
    /// Wrapper used to read a translated term back as XML.
    const WRAPPER: &'static str = "div";

    /// Every term in document order, repeated terms included.
    pub fn extract(arch: &XmlElement) -> Vec<String> {
        let mut terms = Vec::new();
        Self::translate(arch, &mut |term: &str| {
            terms.push(term.to_owned());
            None
        });
        terms
    }

    /// A copy of the arch with each term replaced by what `translation`
    /// gives for it (`None` keeps the term). A translated text that is not
    /// well-formed XML is ignored.
    pub fn translate(
        arch: &XmlElement,
        translation: &mut dyn FnMut(&str) -> Option<String>,
    ) -> XmlElement {
        let mut translated = arch.clone();
        Self::process(&mut translated, translation);
        translated
    }

    pub(crate) fn is_translatable_attribute(name: &str) -> bool {
        Self::TRANSLATED_ATTRIBUTES.contains(&name) || name.ends_with(Self::TRANSLATE_SUFFIX)
    }

    fn process(element: &mut XmlElement, translation: &mut dyn FnMut(&str) -> Option<String>) {
        if Self::SKIPPED_ELEMENTS.contains(&element.name.as_str()) {
            return;
        }
        if element.name == Self::ATTRIBUTE_ELEMENT
            && !Self::is_translatable_attribute(element.attribute("name").unwrap_or_default())
        {
            return;
        }
        let mut children = Vec::with_capacity(element.children.len());
        let mut run = Vec::new();
        for child in std::mem::take(&mut element.children) {
            match child {
                XmlNode::Element(child) if !Self::is_inline(&child) => {
                    Self::flush(&mut run, &mut children, translation);
                    let mut child = child;
                    Self::process(&mut child, translation);
                    children.push(XmlNode::Element(child));
                }
                inline_or_text => run.push(inline_or_text),
            }
        }
        Self::flush(&mut run, &mut children, translation);
        element.children = children;
        let calls_template = element.attribute("t-call").is_some();
        for attribute in &mut element.attributes {
            let term = attribute.value.trim();
            if calls_template
                || term.is_empty()
                || !Self::is_translatable_attribute(&attribute.name)
            {
                continue;
            }
            if let Some(translated) = translation(term) {
                attribute.value = translated;
            }
        }
    }

    /// Translates a run of text and inline elements as one term.
    fn flush(
        run: &mut Vec<XmlNode>,
        children: &mut Vec<XmlNode>,
        translation: &mut dyn FnMut(&str) -> Option<String>,
    ) {
        let nodes = std::mem::take(run);
        if !nodes.iter().any(Self::has_text) {
            children.extend(nodes);
            return;
        }
        let content = XmlDocumentWriter::write_nodes(&nodes);
        let term = content.trim();
        let replaced = translation(term)
            .map(|translated| content.replacen(term, &translated, 1))
            .and_then(|replaced| {
                XmlDocumentParser::parse(&format!("<{0}>{replaced}</{0}>", Self::WRAPPER)).ok()
            })
            .filter(|wrapper| {
                wrapper.children.iter().all(|child| match child {
                    XmlNode::Element(element) => Self::is_inline(element),
                    XmlNode::Text(_) => true,
                })
            });
        match replaced {
            Some(wrapper) => children.extend(wrapper.children),
            None => children.extend(nodes),
        }
    }

    /// Inline elements without directives, made only of inline elements.
    fn is_inline(element: &XmlElement) -> bool {
        Self::INLINE_ELEMENTS.contains(&element.name.as_str())
            && !element.attributes.iter().any(|attribute| {
                attribute.name.starts_with("t-")
                    || attribute.name == "groups"
                    || attribute.name.ends_with(Self::TRANSLATE_SUFFIX)
            })
            && element.child_elements().all(Self::is_inline)
    }

    fn has_text(node: &XmlNode) -> bool {
        match node {
            XmlNode::Text(text) => !text.trim().is_empty(),
            XmlNode::Element(element) => {
                element.attributes.iter().any(|attribute| {
                    Self::is_translatable_attribute(&attribute.name)
                        && !attribute.value.trim().is_empty()
                }) || element.children.iter().any(Self::has_text)
            }
        }
    }
}
