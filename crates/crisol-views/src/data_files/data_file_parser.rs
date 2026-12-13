use crate::{
    DataFile, DataRecord, DeclaredModel, ViewError, XmlDocumentParser, XmlElement, XmlNode,
};

pub struct DataFileParser;

impl DataFileParser {
    const ROOT: &'static str = "crisol";
    // Data files written for other tools have this root; they are read the same way.
    const IMPORTED_ROOT: &'static str = "odoo";
    const NOUPDATE_ATTRIBUTE: &'static str = "noupdate";
    const TRUE_VALUES: [&'static str; 3] = ["1", "True", "true"];

    const ARCH_FIELD: &'static str = "arch";
    const QWEB_ROOT: &'static str = "t";

    pub fn parse(source: &str) -> Result<DataFile, ViewError> {
        Self::from_element(XmlDocumentParser::parse_keeping_whitespace(source)?)
    }

    pub fn from_element(mut root: XmlElement) -> Result<DataFile, ViewError> {
        Self::strip_outside_templates(&mut root);
        if root.name != Self::ROOT && root.name != Self::IMPORTED_ROOT {
            return Err(ViewError::InvalidDataFile(format!(
                "the root element must be <{}>, not <{}>",
                Self::ROOT,
                root.name
            )));
        }
        let mut data_file = DataFile::default();
        Self::collect(&root, Self::noupdate(&root, false), &mut data_file)?;
        Ok(data_file)
    }

    fn noupdate(element: &XmlElement, inherited: bool) -> bool {
        element
            .attribute(Self::NOUPDATE_ATTRIBUTE)
            .map_or(inherited, |value| Self::TRUE_VALUES.contains(&value))
    }

    fn collect(
        container: &XmlElement,
        noupdate: bool,
        data_file: &mut DataFile,
    ) -> Result<(), ViewError> {
        for element in container.child_elements() {
            match element.name.as_str() {
                "record" => data_file
                    .records
                    .push(DataRecord::from_element(element, noupdate)?),
                "template" => data_file
                    .records
                    .push(DataRecord::from_template(element, noupdate)?),
                "model" => data_file.models.push(DeclaredModel::from_element(element)?),
                "data" => Self::collect(element, Self::noupdate(element, noupdate), data_file)?,
                other => {
                    return Err(ViewError::InvalidDataFile(format!(
                        "unsupported element <{other}>"
                    )));
                }
            }
        }
        Ok(())
    }

    fn strip_outside_templates(element: &mut XmlElement) {
        element.children.retain(|node| !node.is_blank_text());
        for child in &mut element.children {
            let XmlNode::Element(child) = child else {
                continue;
            };
            match child.name.as_str() {
                "template" => {}
                "record" if child.attribute("model") == Some(DataRecord::VIEW_MODEL) => {
                    child.children.retain(|node| !node.is_blank_text());
                    for field in child
                        .children
                        .iter_mut()
                        .filter_map(XmlNode::as_element_mut)
                    {
                        field.children.retain(|node| !node.is_blank_text());
                        let qweb_arch = field.attribute("name") == Some(Self::ARCH_FIELD)
                            && field
                                .child_elements()
                                .next()
                                .is_some_and(|arch| arch.name == Self::QWEB_ROOT);
                        if !qweb_arch {
                            field.strip_blank_text();
                        }
                    }
                }
                _ => Self::strip_outside_templates(child),
            }
        }
    }
}
