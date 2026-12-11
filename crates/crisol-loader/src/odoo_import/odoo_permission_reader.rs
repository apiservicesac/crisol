use crisol_views::{XmlDocumentParser, XmlElement, XmlNode};

use crate::{LoaderError, OdooPermission, OdooPermissionSource};

/// Reads Odoo security files: `ir.model.access.csv`, `ir.access.csv` and
/// the `ir.rule`, `ir.access` and `ir.model.access` records of XML files.
pub struct OdooPermissionReader;

impl OdooPermissionReader {
    pub(crate) const RECORD_RULE_GROUPS: &'static str = "groups";
    const TRUE_VALUES: [&'static str; 3] = ["1", "True", "true"];

    /// Whether a CSV file holds Odoo permissions (by its name).
    pub fn is_odoo_csv(path: &str) -> bool {
        Self::csv_source(path).is_some()
    }

    fn csv_source(path: &str) -> Option<OdooPermissionSource> {
        let file_name = path.rsplit('/').next().unwrap_or(path);
        OdooPermissionSource::from_model(file_name.strip_suffix(".csv")?)
            .filter(|source| *source != OdooPermissionSource::RecordRule)
    }

    pub fn read_csv(path: &str, content: &str) -> Result<Vec<OdooPermission>, LoaderError> {
        let invalid = |reason: String| LoaderError::File {
            path: path.to_owned(),
            reason,
        };
        let source = Self::csv_source(path)
            .ok_or_else(|| invalid("not an Odoo security file".to_owned()))?;
        let mut reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(content.as_bytes());
        let headers: Vec<String> = reader
            .headers()
            .map_err(|error| invalid(error.to_string()))?
            .iter()
            .map(|header| header.replace('/', ":"))
            .collect();
        let mut permissions = Vec::new();
        for row in reader.records() {
            let row = row.map_err(|error| invalid(error.to_string()))?;
            let cell = |name: &str| {
                headers
                    .iter()
                    .position(|header| header == name)
                    .and_then(|position| row.get(position))
                    .unwrap_or_default()
                    .to_owned()
            };
            let flag = |name: &str| Self::TRUE_VALUES.contains(&cell(name).as_str());
            let operations = match source {
                OdooPermissionSource::Access => {
                    OdooPermission::operations_of_letters(&cell("operation"))
                }
                _ => OdooPermission::operations_of(
                    flag("perm_read"),
                    flag("perm_write"),
                    flag("perm_create"),
                    flag("perm_unlink"),
                ),
            };
            let group = cell("group_id:id");
            let domain = cell("domain");
            let active = cell("active");
            permissions.push(OdooPermission {
                xml_id: cell("id"),
                source,
                name: cell("name"),
                model_reference: cell("model_id:id"),
                group_references: if group.is_empty() {
                    Vec::new()
                } else {
                    vec![group]
                },
                operations,
                domain: (!domain.is_empty()).then_some(domain),
                active: active.is_empty() || Self::TRUE_VALUES.contains(&active.as_str()),
            });
        }
        Ok(permissions)
    }

    /// The Odoo permission records of an XML data file.
    pub fn read_xml(root: &XmlElement) -> Vec<OdooPermission> {
        let mut permissions = Vec::new();
        Self::collect(root, &mut permissions);
        permissions
    }

    /// Whether an element is a record of an Odoo security model.
    pub(crate) fn is_odoo_record(element: &XmlElement) -> bool {
        element.name == "record"
            && element
                .attribute("model")
                .is_some_and(|model| OdooPermissionSource::from_model(model).is_some())
    }

    /// Removes the Odoo permission records, leaving the rest of the file.
    pub fn strip(element: &mut XmlElement) {
        element.children.retain(|node| match node {
            XmlNode::Element(child) => !Self::is_odoo_record(child),
            XmlNode::Text(_) => true,
        });
        for node in &mut element.children {
            if let Some(child) = node.as_element_mut() {
                Self::strip(child);
            }
        }
    }

    /// Parses a file that may hold Odoo permission records.
    pub fn parse(content: &str) -> Result<XmlElement, LoaderError> {
        Ok(XmlDocumentParser::parse(content)?)
    }

    fn collect(element: &XmlElement, permissions: &mut Vec<OdooPermission>) {
        for child in element.child_elements() {
            if Self::is_odoo_record(child) {
                permissions.push(Self::record(child));
            } else {
                Self::collect(child, permissions);
            }
        }
    }

    fn record(element: &XmlElement) -> OdooPermission {
        let source = element
            .attribute("model")
            .and_then(OdooPermissionSource::from_model)
            .unwrap_or(OdooPermissionSource::RecordRule);
        let field = |name: &str| {
            element
                .child_elements()
                .find(|field| field.attribute("name") == Some(name))
        };
        let text = |name: &str| {
            field(name).map(|field| {
                field
                    .attribute("eval")
                    .map(str::to_owned)
                    .unwrap_or_else(|| Self::text_of(field))
            })
        };
        let reference = |name: &str| {
            field(name)
                .and_then(|field| field.attribute("ref"))
                .map(str::to_owned)
        };
        let flag = |name: &str, default: bool| {
            text(name).map_or(default, |value| Self::TRUE_VALUES.contains(&value.trim()))
        };
        let groups = match source {
            OdooPermissionSource::RecordRule => field(Self::RECORD_RULE_GROUPS)
                .and_then(|field| field.attribute("eval"))
                .map(Self::references)
                .unwrap_or_default(),
            _ => reference("group_id").into_iter().collect(),
        };
        let operations = match source {
            OdooPermissionSource::Access => {
                OdooPermission::operations_of_letters(&text("operation").unwrap_or_default())
            }
            _ => OdooPermission::operations_of(
                flag("perm_read", true),
                flag("perm_write", true),
                flag("perm_create", true),
                flag("perm_unlink", true),
            ),
        };
        let domain = match source {
            OdooPermissionSource::RecordRule => text("domain_force"),
            _ => text("domain"),
        };
        OdooPermission {
            xml_id: element.attribute("id").unwrap_or_default().to_owned(),
            source,
            name: text("name").unwrap_or_default(),
            model_reference: reference("model_id").unwrap_or_default(),
            group_references: groups,
            operations,
            domain: domain.filter(|domain| !domain.trim().is_empty()),
            active: flag("active", true),
        }
    }

    /// The `ref('module.name')` of an `eval` expression.
    fn references(expression: &str) -> Vec<String> {
        expression
            .split("ref(")
            .skip(1)
            .filter_map(|rest| {
                let quote = rest.chars().next()?;
                let rest = rest.get(1..)?;
                rest.split(quote).next().map(str::to_owned)
            })
            .collect()
    }

    fn text_of(element: &XmlElement) -> String {
        element
            .children
            .iter()
            .filter_map(|node| match node {
                XmlNode::Text(text) => Some(text.as_str()),
                XmlNode::Element(_) => None,
            })
            .collect::<String>()
            .trim()
            .to_owned()
    }
}
