use crisol_core::{NullsPosition, Order, OrderDirection};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::LitStr;
use syn::parse::{Parse, ParseStream};

pub(crate) struct ModelOrder {
    order: Order,
}

impl Parse for ModelOrder {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let text: LitStr = input.parse()?;
        let order =
            Order::parse(&text.value()).map_err(|error| syn::Error::new(text.span(), error))?;
        Ok(Self { order })
    }
}

impl ToTokens for ModelOrder {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let terms = self.order.terms().iter().map(|term| {
            let field_name = &term.field_name;
            let direction = match term.direction {
                OrderDirection::Ascending => quote!(Ascending),
                OrderDirection::Descending => quote!(Descending),
            };
            let nulls = term.nulls.map(|position| {
                let position = match position {
                    NullsPosition::First => quote!(First),
                    NullsPosition::Last => quote!(Last),
                };
                quote!(.nulls(::crisol_core::NullsPosition::#position))
            });
            quote! {
                .then(
                    ::crisol_core::OrderTerm::new(
                        #field_name,
                        ::crisol_core::OrderDirection::#direction,
                    )
                    #nulls
                )
            }
        });
        tokens.extend(quote!(::crisol_core::Order::default() #(#terms)*));
    }
}
