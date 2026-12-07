use syn::LitStr;

/// One `inherits = "res.partner:partner_id"` of `#[model]`: the parent model
/// and the many2one that links to it.
pub(crate) struct ModelDelegation {
    pub parent_model: String,
    pub link_field: String,
    pub literal: LitStr,
}

impl ModelDelegation {
    pub(crate) fn parse(literal: LitStr) -> syn::Result<Self> {
        let value = literal.value();
        let invalid = || {
            syn::Error::new_spanned(
                &literal,
                "`inherits` takes \"parent.model:link_field\", e.g. \"res.partner:partner_id\"",
            )
        };
        let (parent_model, link_field) = value.split_once(':').ok_or_else(invalid)?;
        let (parent_model, link_field) = (parent_model.trim(), link_field.trim());
        if parent_model.is_empty() || link_field.is_empty() || link_field.contains('.') {
            return Err(invalid());
        }
        Ok(Self {
            parent_model: parent_model.to_owned(),
            link_field: link_field.to_owned(),
            literal,
        })
    }
}
