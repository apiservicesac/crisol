use crisol_core::BoxFuture;
use crisol_orm::{Environment, OrmError, ViewProcessor};
use crisol_views::{XmlElement, XmlNode};

use super::CompanyCountry;

/// Labels the tax ID of contact and company forms as the current company's
/// country calls it (`vat_label`: RUC, NIF, EIN...), Odoo's
/// `format.vat.label.mixin`: `<field name="vat">` and `<label for="vat">`
/// take it as their `string`.
pub struct VatLabelProcessor;

impl VatLabelProcessor {
    pub const MODELS: [&'static str; 2] = ["res.partner", "res.company"];
    pub const VAT_FIELD: &'static str = "vat";
    pub const LABEL_FIELD: &'static str = "vat_label";

    pub const FORM: &'static str = "form";

    async fn apply(
        environment: &mut Environment,
        model: &str,
        view_type: &str,
        arch: &mut XmlElement,
    ) -> Result<(), OrmError> {
        if view_type != Self::FORM || !Self::MODELS.contains(&model) {
            return Ok(());
        }
        let label = CompanyCountry::read(environment, Self::LABEL_FIELD)
            .await?
            .and_then(|value| value.as_text().map(str::to_owned))
            .filter(|label| !label.is_empty());
        if let Some(label) = label {
            Self::relabel(arch, &label);
        }
        Ok(())
    }

    fn relabel(element: &mut XmlElement, label: &str) {
        let names_vat = (element.name == "field"
            && element.attribute("name") == Some(Self::VAT_FIELD))
            || (element.name == "label" && element.attribute("for") == Some(Self::VAT_FIELD));
        if names_vat {
            element.set_attribute("string", label);
        }
        for child in element
            .children
            .iter_mut()
            .filter_map(XmlNode::as_element_mut)
        {
            Self::relabel(child, label);
        }
    }
}

impl ViewProcessor for VatLabelProcessor {
    fn process<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        view_type: &'a str,
        arch: &'a mut XmlElement,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::apply(environment, model, view_type, arch))
    }
}
