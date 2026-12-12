use syn::ext::IdentExt;
use syn::{Fields, Ident, LitStr, Variant};

use crate::field_label::FieldLabel;

pub(crate) struct SelectionVariant {
    pub ident: Ident,
    pub code: LitStr,
    pub label: LitStr,
}

impl SelectionVariant {
    pub(crate) const ATTRIBUTE: &'static str = "selection";

    pub(crate) fn parse(variant: &Variant) -> syn::Result<Self> {
        if !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                variant,
                "the options of a selection carry no data",
            ));
        }
        let mut code: Option<LitStr> = None;
        let mut label: Option<LitStr> = None;
        for attribute in variant
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident(Self::ATTRIBUTE))
        {
            attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("code") {
                    code = Some(meta.value()?.parse()?);
                } else if meta.path.is_ident("label") {
                    label = Some(meta.value()?.parse()?);
                } else {
                    return Err(meta.error("unknown option; expected `code` or `label`"));
                }
                Ok(())
            })?;
        }
        let name = Self::snake_case(&variant.ident.unraw().to_string());
        let text = |text: &str| LitStr::new(text, variant.ident.span());
        Ok(Self {
            ident: variant.ident.clone(),
            label: label.unwrap_or_else(|| text(&FieldLabel::from_field_name(&name))),
            code: code.unwrap_or_else(|| text(&name)),
        })
    }

    fn snake_case(name: &str) -> String {
        let mut snake = String::with_capacity(name.len() + 4);
        for character in name.chars() {
            if character.is_uppercase() && !snake.is_empty() {
                snake.push('_');
            }
            snake.extend(character.to_lowercase());
        }
        snake
    }
}
