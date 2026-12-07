use crisol_core::BoxFuture;
use crisol_orm::{Environment, OrmError, ViewProcessor};
use crisol_views::{XmlElement, XmlNode};

use super::CompanyCountry;

/// Orders the zip, city and state fields of the address blocks of a form
/// (`<div class="o_address_format">`) as the address format of the current
/// company's country writes them, Odoo's `_view_get_address`: the first of
/// them in the format's city line stays where it is, the others of that line
/// follow it in the format's order, and those the line lacks come after.
pub struct AddressFormatProcessor;

impl AddressFormatProcessor {
    pub const ADDRESS_CLASS: &'static str = "o_address_format";
    pub const ARRANGED_FIELDS: [&'static str; 3] = ["zip", "city", "state_id"];
    pub const CITY_PLACEHOLDER: &'static str = "%(city)s";
    pub const FORMAT_FIELD: &'static str = "address_format";

    pub const FORM: &'static str = "form";

    async fn apply(
        environment: &mut Environment,
        view_type: &str,
        arch: &mut XmlElement,
    ) -> Result<(), OrmError> {
        if view_type != Self::FORM || !Self::has_address(arch) {
            return Ok(());
        }
        let Some(format) = Self::company_format(environment).await? else {
            return Ok(());
        };
        let order = Self::city_line_order(&format);
        if !order.is_empty() {
            Self::arrange(arch, &order);
        }
        Ok(())
    }

    /// The fields of the format's city line, in its order (`state_code` and
    /// `state_name` are the state field).
    pub fn city_line_order(format: &str) -> Vec<&'static str> {
        let Some(line) = format
            .lines()
            .find(|line| line.contains(Self::CITY_PLACEHOLDER))
        else {
            return Vec::new();
        };
        let mut found: Vec<(usize, &'static str)> = [
            ("%(zip)s", "zip"),
            ("%(city)s", "city"),
            ("%(state_code)s", "state_id"),
            ("%(state_name)s", "state_id"),
        ]
        .into_iter()
        .filter_map(|(placeholder, field)| line.find(placeholder).map(|position| (position, field)))
        .collect();
        found.sort();
        let mut order: Vec<&'static str> = Vec::new();
        for (_, field) in found {
            if !order.contains(&field) {
                order.push(field);
            }
        }
        order
    }

    /// Reorders the address blocks of an arch for a city line order.
    pub fn arrange(element: &mut XmlElement, order: &[&str]) {
        if Self::is_address_block(element) {
            Self::arrange_block(element, order);
        }
        for child in element
            .children
            .iter_mut()
            .filter_map(XmlNode::as_element_mut)
        {
            Self::arrange(child, order);
        }
    }

    fn arrange_block(block: &mut XmlElement, order: &[&str]) {
        let Some(first) = order.first() else {
            return;
        };
        let mut following: Vec<&str> = order[1..].to_vec();
        following.extend(
            Self::ARRANGED_FIELDS
                .iter()
                .filter(|field| !order.contains(field)),
        );
        let mut moved = Vec::new();
        for field_name in &following {
            if let Some(position) = Self::position(block, field_name) {
                moved.push(block.children.remove(position));
            }
        }
        let Some(anchor) = Self::position(block, first) else {
            block.children.extend(moved);
            return;
        };
        for (offset, node) in moved.into_iter().enumerate() {
            block.children.insert(anchor + 1 + offset, node);
        }
    }

    fn position(block: &XmlElement, field_name: &str) -> Option<usize> {
        block.children.iter().position(|node| {
            node.as_element().is_some_and(|element| {
                element.name == "field" && element.attribute("name") == Some(field_name)
            })
        })
    }

    fn has_address(element: &XmlElement) -> bool {
        Self::is_address_block(element) || element.child_elements().any(Self::has_address)
    }

    fn is_address_block(element: &XmlElement) -> bool {
        element.attribute("class").is_some_and(|classes| {
            classes
                .split_whitespace()
                .any(|class| class == Self::ADDRESS_CLASS)
        })
    }

    /// The address format of the current company's country.
    async fn company_format(environment: &mut Environment) -> Result<Option<String>, OrmError> {
        Ok(CompanyCountry::read(environment, Self::FORMAT_FIELD)
            .await?
            .and_then(|value| value.as_text().map(str::to_owned)))
    }
}

impl ViewProcessor for AddressFormatProcessor {
    fn process<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        view_type: &'a str,
        arch: &'a mut XmlElement,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = model;
        Box::pin(Self::apply(environment, view_type, arch))
    }
}
