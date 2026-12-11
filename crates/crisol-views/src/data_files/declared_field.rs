use crate::{DataValue, SelectionOption, ViewError, XmlElement};

/// A `<field>` of a `<model>` declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredField {
    pub name: String,
    pub field_type: String,
    pub string: Option<String>,
    pub help: Option<String>,
    pub required: bool,
    pub comodel: Option<String>,
    pub inverse: Option<String>,
    pub options: Vec<SelectionOption>,
    /// Settings parameters (Odoo `config_parameter`, `implied_group`,
    /// `group`, `default_model`), as `name="value"` attributes.
    pub settings: Vec<(String, String)>,
}

impl DeclaredField {
    pub(crate) const FIELD_TYPES: [&'static str; 13] = [
        "char",
        "text",
        "boolean",
        "integer",
        "float",
        "monetary",
        "date",
        "datetime",
        "selection",
        "many2one",
        "one2many",
        "many2many",
        "json",
    ];
    pub(crate) const RELATIONAL_TYPES: [&'static str; 3] = ["many2one", "one2many", "many2many"];
    pub(crate) const SETTINGS_ATTRIBUTES: [&'static str; 4] = [
        "config_parameter",
        "implied_group",
        "group",
        "default_model",
    ];

    pub(crate) fn from_element(model: &str, element: &XmlElement) -> Result<Self, ViewError> {
        let name = element.required_attribute("name")?;
        let invalid = |reason: &str| ViewError::InvalidModelField {
            model: model.to_string(),
            field: name.to_string(),
            reason: reason.to_string(),
        };
        let field_type = element.required_attribute("type")?;
        if !Self::FIELD_TYPES.contains(&field_type) {
            return Err(invalid(&format!("unknown type `{field_type}`")));
        }
        let required = match element.attribute("required") {
            Some(text) => DataValue::parse_boolean(text)
                .ok_or_else(|| invalid("`required` must be 1 or 0"))?,
            None => false,
        };
        let options = element
            .child_elements()
            .map(|child| match child.name == "option" {
                true => SelectionOption::from_element(child),
                false => Err(invalid(&format!("unexpected element <{}>", child.name))),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let field = Self {
            name: name.to_string(),
            field_type: field_type.to_string(),
            string: element.attribute("string").map(str::to_string),
            help: element.attribute("help").map(str::to_string),
            required,
            comodel: element.attribute("comodel").map(str::to_string),
            inverse: element.attribute("inverse").map(str::to_string),
            options,
            settings: Self::SETTINGS_ATTRIBUTES
                .iter()
                .filter_map(|attribute| {
                    element
                        .attribute(attribute)
                        .map(|value| ((*attribute).to_string(), value.to_string()))
                })
                .collect(),
        };
        field.validate().map_err(invalid)?;
        Ok(field)
    }

    fn validate(&self) -> Result<(), &'static str> {
        let is_selection = self.field_type == "selection";
        let is_relational = Self::RELATIONAL_TYPES.contains(&self.field_type.as_str());
        let rules = [
            (
                is_selection && self.options.is_empty(),
                "a selection field needs <option> children",
            ),
            (
                !is_selection && !self.options.is_empty(),
                "only selection fields take <option> children",
            ),
            (
                is_relational && self.comodel.is_none(),
                "a relational field needs `comodel`",
            ),
            (
                !is_relational && self.comodel.is_some(),
                "only relational fields take `comodel`",
            ),
            (
                self.field_type == "one2many" && self.inverse.is_none(),
                "a one2many field needs `inverse`",
            ),
        ];
        rules
            .into_iter()
            .find(|(broken, _)| *broken)
            .map_or(Ok(()), |(_, reason)| Err(reason))
    }
}
