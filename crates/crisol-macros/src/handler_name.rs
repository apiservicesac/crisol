use quote::format_ident;
use syn::{Ident, Type};

/// Names the hidden handler struct of a method: `__CrisolSaleOrderActionConfirm`
/// for `action_confirm` declared on `SaleOrder`.
pub(crate) struct HandlerName;

impl HandlerName {
    pub(crate) fn of(self_type: &Type, function: &Ident) -> syn::Result<Ident> {
        let type_ident = match self_type {
            Type::Path(type_path) => type_path.path.segments.last().map(|segment| &segment.ident),
            _ => None,
        }
        .ok_or_else(|| {
            syn::Error::new_spanned(self_type, "`#[methods]` needs an `impl StructName` block")
        })?;
        let method = function
            .to_string()
            .split('_')
            .filter(|word| !word.is_empty())
            .map(Self::capitalize)
            .collect::<String>();
        Ok(format_ident!(
            "__Crisol{}{}",
            type_ident,
            method,
            span = function.span()
        ))
    }

    fn capitalize(word: &str) -> String {
        let mut characters = word.chars();
        match characters.next() {
            Some(first) => first.to_uppercase().chain(characters).collect(),
            None => String::new(),
        }
    }
}
