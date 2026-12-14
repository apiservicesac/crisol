use crisol_core::{BoxFuture, CodeTerm, Value};
use crisol_module_base::models::Partner;
use crisol_module_base::services::{AddressFormatProcessor, CompanyCountry};
use crisol_orm::{Environment, OrmError, ViewProcessor, ViewType};
use crisol_views::{XmlElement, XmlNode};

use crate::BaseAddressExtendedModule;

pub struct StreetFieldsProcessor;

impl StreetFieldsProcessor {
    pub const STREET_NAME: CodeTerm =
        CodeTerm::new(BaseAddressExtendedModule::NAME, "Street Name", file!());
    pub const HOUSE: CodeTerm = CodeTerm::new(BaseAddressExtendedModule::NAME, "House", file!());
    pub const DOOR: CodeTerm = CodeTerm::new(BaseAddressExtendedModule::NAME, "Door", file!());
    pub const PLACEHOLDERS: [CodeTerm; 3] = [Self::STREET_NAME, Self::HOUSE, Self::DOOR];
    const STREET_PARTS: [(&'static str, CodeTerm); 3] = [
        ("street_name", Self::STREET_NAME),
        ("street_number", Self::HOUSE),
        ("street_number2", Self::DOOR),
    ];

    async fn apply(
        environment: &mut Environment,
        model: &str,
        view_type: ViewType,
        arch: &mut XmlElement,
    ) -> Result<(), OrmError> {
        if view_type != ViewType::Form || model != Partner::NAME {
            return Ok(());
        }
        let enforce = CompanyCountry::read(environment, "enforce_cities").await?
            == Some(Value::Boolean(true));
        let placeholders: Vec<(&'static str, String)> = Self::STREET_PARTS
            .iter()
            .map(|(name, term)| (*name, environment.translate(term)))
            .collect();
        Self::rewrite(arch, enforce, &placeholders);
        Ok(())
    }

    fn rewrite(
        element: &mut XmlElement,
        enforce_cities: bool,
        placeholders: &[(&'static str, String)],
    ) {
        let is_block = element.attribute("class").is_some_and(|classes| {
            classes
                .split_whitespace()
                .any(|class| class == AddressFormatProcessor::ADDRESS_CLASS)
        });
        if is_block {
            Self::rewrite_block(element, enforce_cities, placeholders);
            return;
        }
        for child in element
            .children
            .iter_mut()
            .filter_map(XmlNode::as_element_mut)
        {
            Self::rewrite(child, enforce_cities, placeholders);
        }
    }

    fn rewrite_block(
        block: &mut XmlElement,
        enforce_cities: bool,
        placeholders: &[(&'static str, String)],
    ) {
        let field = |block: &XmlElement, name: &str| {
            block.children.iter().position(|node| {
                node.as_element().is_some_and(|element| {
                    element.name == "field" && element.attribute("name") == Some(name)
                })
            })
        };
        if let Some(position) = field(block, "street") {
            if let Some(street) = block.children[position].as_element_mut() {
                street.set_attribute("invisible", "1");
            }
            for (offset, (name, placeholder)) in placeholders.iter().enumerate() {
                let mut part = XmlElement::new("field");
                part.set_attribute("name", *name);
                part.set_attribute("placeholder", placeholder.as_str());
                part.set_attribute("class", "o_address_street");
                block
                    .children
                    .insert(position + 1 + offset, XmlNode::Element(part));
            }
        }
        if enforce_cities && let Some(position) = field(block, "city") {
            if let Some(city) = block.children[position].as_element_mut() {
                city.set_attribute("invisible", "1");
            }
            let mut city_id = XmlElement::new("field");
            city_id.set_attribute("name", "city_id");
            city_id.set_attribute("placeholder", "City");
            city_id.set_attribute("class", "o_address_city");
            city_id.set_attribute("domain", "[('country_id', '=', country_id)]");
            block
                .children
                .insert(position + 1, XmlNode::Element(city_id));
        }
    }
}

impl ViewProcessor for StreetFieldsProcessor {
    fn process<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        view_type: ViewType,
        arch: &'a mut XmlElement,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::apply(environment, model, view_type, arch))
    }
}
