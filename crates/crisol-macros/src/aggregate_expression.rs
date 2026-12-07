use proc_macro2::TokenStream;
use quote::quote;
use syn::LitStr;

/// An aggregate written as `"sum(order_line.price_subtotal)"` or `"count(order_line)"`,
/// checked at compile time.
pub(crate) struct AggregateExpression {
    function: &'static str,
    relation_field: String,
    target_field: Option<String>,
}

impl AggregateExpression {
    const FUNCTIONS: [(&'static str, &'static str); 4] = [
        ("sum", "Sum"),
        ("count", "Count"),
        ("min", "Min"),
        ("max", "Max"),
    ];

    pub(crate) fn parse(literal: &LitStr) -> syn::Result<Self> {
        let text = literal.value();
        let invalid = |reason: &str| {
            syn::Error::new_spanned(
                literal,
                format!(
                    "invalid aggregate `{text}`: {reason}; expected `sum(relation.field)`, \
                     `min(relation.field)`, `max(relation.field)` or `count(relation)`"
                ),
            )
        };
        let (function_name, rest) = text
            .trim()
            .split_once('(')
            .ok_or_else(|| invalid("missing `(`"))?;
        let arguments = rest
            .strip_suffix(')')
            .ok_or_else(|| invalid("missing closing `)`"))?;
        let function = Self::FUNCTIONS
            .iter()
            .find(|(name, _)| *name == function_name.trim())
            .map(|(_, variant)| *variant)
            .ok_or_else(|| invalid("unknown function"))?;
        let (relation_field, target_field) = match arguments.trim().split_once('.') {
            Some((relation, target)) => (relation.trim(), Some(target.trim())),
            None => (arguments.trim(), None),
        };
        let is_identifier = |name: &str| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '_')
        };
        if !is_identifier(relation_field) {
            return Err(invalid("the relation must be a one2many field name"));
        }
        match (function, target_field) {
            ("Count", Some(_)) => Err(invalid("`count` takes only the relation")),
            ("Count", None) => Ok(Self {
                function,
                relation_field: relation_field.to_owned(),
                target_field: None,
            }),
            (_, Some(target)) if is_identifier(target) => Ok(Self {
                function,
                relation_field: relation_field.to_owned(),
                target_field: Some(target.to_owned()),
            }),
            _ => Err(invalid("this function needs `relation.field`")),
        }
    }

    pub(crate) fn tokens(&self) -> TokenStream {
        let function = syn::Ident::new(self.function, proc_macro2::Span::call_site());
        let relation_field = &self.relation_field;
        let target_field = match &self.target_field {
            Some(target) => quote!(::core::option::Option::Some(#target)),
            None => quote!(::core::option::Option::None),
        };
        quote! {
            ::crisol_core::AggregateDefinition::of(
                ::crisol_core::AggregateFunction::#function,
                #relation_field,
                #target_field,
            )
        }
    }
}
