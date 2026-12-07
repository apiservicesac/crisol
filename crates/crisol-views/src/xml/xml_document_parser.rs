use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::{ViewError, XmlAttribute, XmlElement, XmlNode};

/// Reads an XML document into an [`XmlElement`] tree. Comments and processing
/// instructions are dropped, as is whitespace-only text between elements
/// unless the document is a QWeb template, where it is part of the output.
pub struct XmlDocumentParser;

impl XmlDocumentParser {
    pub fn parse(source: &str) -> Result<XmlElement, ViewError> {
        Self::parse_with(source, false)
    }

    /// Keeps whitespace-only text between elements, as QWeb templates need:
    /// `<b>a</b> <i>b</i>` renders with its space.
    pub fn parse_keeping_whitespace(source: &str) -> Result<XmlElement, ViewError> {
        Self::parse_with(source, true)
    }

    fn parse_with(source: &str, keep_blank_text: bool) -> Result<XmlElement, ViewError> {
        let mut reader = Reader::from_str(source);
        let mut open_elements: Vec<XmlElement> = Vec::new();
        let mut root: Option<XmlElement> = None;
        loop {
            match reader.read_event()? {
                Event::Start(start) => open_elements.push(Self::element(&start)?),
                Event::Empty(start) => {
                    Self::close(
                        Self::element(&start)?,
                        &mut open_elements,
                        &mut root,
                        keep_blank_text,
                    )?;
                }
                Event::End(_) => {
                    let element = open_elements
                        .pop()
                        .ok_or_else(|| ViewError::InvalidXml("unexpected closing tag".into()))?;
                    Self::close(element, &mut open_elements, &mut root, keep_blank_text)?;
                }
                Event::Text(text) => Self::append_text(&mut open_elements, &text.xml10_content())?,
                Event::CData(data) => Self::append_text(&mut open_elements, &data.xml10_content())?,
                Event::GeneralRef(reference) => {
                    Self::append_text(&mut open_elements, &Self::resolve_reference(&reference)?)?;
                }
                Event::Comment(_) | Event::Decl(_) | Event::PI(_) | Event::DocType(_) => {}
                Event::Eof => break,
            }
        }
        if let Some(element) = open_elements.last() {
            return Err(ViewError::InvalidXml(format!(
                "element <{}> is not closed",
                element.name
            )));
        }
        root.ok_or_else(|| ViewError::InvalidXml("the document has no root element".into()))
    }

    fn element(start: &BytesStart) -> Result<XmlElement, ViewError> {
        let mut element = XmlElement::new(start.name().into_inner());
        for attribute in start.attributes() {
            let attribute = attribute.map_err(quick_xml::Error::from)?;
            let value = attribute.normalized_value(XmlVersion::Implicit1_0)?;
            element
                .attributes
                .push(XmlAttribute::new(attribute.key.into_inner(), value));
        }
        Ok(element)
    }

    fn close(
        mut element: XmlElement,
        open_elements: &mut [XmlElement],
        root: &mut Option<XmlElement>,
        keep_blank_text: bool,
    ) -> Result<(), ViewError> {
        if !keep_blank_text {
            element.children.retain(|node| !node.is_blank_text());
        }
        match open_elements.last_mut() {
            Some(parent) => parent.children.push(XmlNode::Element(element)),
            None if root.is_some() => {
                return Err(ViewError::InvalidXml(
                    "the document has several root elements".into(),
                ));
            }
            None => *root = Some(element),
        }
        Ok(())
    }

    fn append_text(open_elements: &mut [XmlElement], text: &str) -> Result<(), ViewError> {
        let Some(parent) = open_elements.last_mut() else {
            return match text.trim().is_empty() {
                true => Ok(()),
                false => Err(ViewError::InvalidXml(
                    "text outside the root element".into(),
                )),
            };
        };
        match parent.children.last_mut() {
            Some(XmlNode::Text(existing)) => existing.push_str(text),
            _ => parent.children.push(XmlNode::Text(text.to_string())),
        }
        Ok(())
    }

    fn resolve_reference(reference: &BytesRef) -> Result<String, ViewError> {
        if let Some(character) = reference.resolve_char_ref()? {
            return Ok(character.to_string());
        }
        resolve_predefined_entity(reference)
            .map(str::to_string)
            .ok_or_else(|| ViewError::InvalidXml(format!("unknown entity &{};", &**reference)))
    }
}
