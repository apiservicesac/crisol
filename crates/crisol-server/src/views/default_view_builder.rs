use crisol_core::{FieldDefinition, FieldKind};
use crisol_orm::{ModelSchema, ViewType};
use crisol_views::{XmlAttribute, XmlElement, XmlNode};

pub(crate) struct DefaultViewBuilder;

impl DefaultViewBuilder {
    pub(crate) const LIST_COLUMNS: usize = 6;

    pub(crate) fn build(schema: &ModelSchema, view_type: ViewType) -> XmlElement {
        let fields = Self::visible_fields(schema);
        match view_type {
            ViewType::Form => {
                let group = Self::element(
                    "group",
                    fields
                        .iter()
                        .map(|field| Self::field(&field.name))
                        .collect(),
                );
                Self::element("form", vec![Self::element("sheet", vec![group])])
            }
            ViewType::Kanban => {
                Self::element("kanban", Self::simple_fields(&fields).take(3).collect())
            }
            ViewType::Pivot => Self::element("pivot", Vec::new()),
            ViewType::Graph => Self::element("graph", Vec::new()),
            ViewType::Calendar => Self::calendar(&fields),
            ViewType::Activity => {
                Self::element("activity", Self::simple_fields(&fields).take(1).collect())
            }
            ViewType::Search => {
                Self::element("search", Self::simple_fields(&fields).take(1).collect())
            }
            ViewType::List | ViewType::Qweb => Self::element(
                "list",
                Self::simple_fields(&fields)
                    .take(Self::LIST_COLUMNS)
                    .collect(),
            ),
        }
    }

    fn calendar(fields: &[&FieldDefinition]) -> XmlElement {
        let mut calendar = Self::element("calendar", Self::simple_fields(fields).take(1).collect());
        if let Some(date) = fields
            .iter()
            .find(|field| matches!(field.kind, FieldKind::Date | FieldKind::DateTime))
        {
            calendar
                .attributes
                .push(XmlAttribute::new("date_start", &date.name));
        }
        calendar
    }

    fn visible_fields(schema: &ModelSchema) -> Vec<&FieldDefinition> {
        let mut fields: Vec<&FieldDefinition> = schema
            .fields()
            .iter()
            .filter(|field| {
                !ModelSchema::is_magic(&field.name) && !field.confidentiality.is_sensitive()
            })
            .collect();
        fields.sort_by_key(|field| field.name != "name");
        fields
    }

    fn simple_fields<'a>(
        fields: &'a [&'a FieldDefinition],
    ) -> impl Iterator<Item = XmlElement> + 'a {
        fields
            .iter()
            .filter(|field| {
                !matches!(
                    field.kind,
                    FieldKind::One2many { .. }
                        | FieldKind::Many2many { .. }
                        | FieldKind::Text
                        | FieldKind::Html
                        | FieldKind::Binary
                        | FieldKind::Image { .. }
                        | FieldKind::Properties
                        | FieldKind::Json
                )
            })
            .map(|field| Self::field(&field.name))
    }

    fn field(name: &str) -> XmlElement {
        let mut element = XmlElement::new("field");
        element.attributes.push(XmlAttribute::new("name", name));
        element
    }

    fn element(name: &str, children: Vec<XmlElement>) -> XmlElement {
        let mut element = XmlElement::new(name);
        element.children = children.into_iter().map(XmlNode::Element).collect();
        element
    }
}
