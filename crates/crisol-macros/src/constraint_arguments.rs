use proc_macro2::Span;
use syn::{Attribute, LitStr};

use crate::string_list::StringList;

/// The arguments of `#[constraint(fields = ["price", "discount"])]`: the
/// fields read for the check and whose changes trigger it.
pub(crate) struct ConstraintArguments {
    pub fields: Vec<LitStr>,
}

impl ConstraintArguments {
    pub(crate) const ATTRIBUTE: &'static str = "constraint";

    pub(crate) fn parse(attribute: &Attribute) -> syn::Result<Self> {
        let mut fields: Option<(Span, Vec<LitStr>)> = None;
        attribute.parse_nested_meta(|meta| {
            if meta.path.is_ident("fields") {
                let span = meta.path.segments[0].ident.span();
                fields = Some((span, StringList::parse_strings(meta.value()?)?));
                Ok(())
            } else {
                Err(meta.error("unknown constraint option; expected `fields`"))
            }
        })?;
        match fields {
            Some((span, fields)) if fields.is_empty() => {
                Err(syn::Error::new(span, "`fields` needs at least one field"))
            }
            Some((_, fields)) => Ok(Self { fields }),
            None => Err(syn::Error::new_spanned(
                attribute,
                "missing fields: `#[constraint(fields = [\"price\", \"discount\"])]`",
            )),
        }
    }
}
