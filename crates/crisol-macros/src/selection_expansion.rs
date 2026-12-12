use std::collections::BTreeSet;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput};

use crate::selection_variant::SelectionVariant;

pub(crate) struct SelectionExpansion;

impl SelectionExpansion {
    pub(crate) fn expand(item: TokenStream) -> TokenStream {
        Self::try_expand(item).unwrap_or_else(syn::Error::into_compile_error)
    }

    fn try_expand(item: TokenStream) -> syn::Result<TokenStream> {
        let item: DeriveInput = syn::parse2(item)?;
        let Data::Enum(data) = &item.data else {
            return Err(syn::Error::new_spanned(
                &item.ident,
                "`Selection` is derived on enums",
            ));
        };
        let variants = data
            .variants
            .iter()
            .map(SelectionVariant::parse)
            .collect::<syn::Result<Vec<_>>>()?;
        if variants.is_empty() {
            return Err(syn::Error::new_spanned(
                &item.ident,
                "a selection needs at least one option",
            ));
        }
        let mut codes = BTreeSet::new();
        for variant in &variants {
            if !codes.insert(variant.code.value()) {
                return Err(syn::Error::new(
                    variant.code.span(),
                    format!("the option `{}` is repeated", variant.code.value()),
                ));
            }
        }
        let ident = &item.ident;
        let idents: Vec<_> = variants.iter().map(|variant| &variant.ident).collect();
        let codes: Vec<_> = variants.iter().map(|variant| &variant.code).collect();
        let labels = variants.iter().map(|variant| &variant.label);
        Ok(quote! {
            impl #ident {
                pub const fn code(self) -> &'static str {
                    match self {
                        #(Self::#idents => #codes,)*
                    }
                }

                pub fn parse(code: &str) -> ::core::option::Option<Self> {
                    match code {
                        #(#codes => ::core::option::Option::Some(Self::#idents),)*
                        _ => ::core::option::Option::None,
                    }
                }
            }

            impl ::crisol_core::typed::Selection for #ident {
                const VARIANTS: &'static [Self] = &[#(Self::#idents),*];
                const OPTIONS: &'static [(&'static str, &'static str)] = &[#((#codes, #labels)),*];

                fn code(self) -> &'static str {
                    self.code()
                }
            }

            impl ::crisol_core::typed::serde::Serialize for #ident {
                fn serialize<S: ::crisol_core::typed::serde::Serializer>(
                    &self,
                    serializer: S,
                ) -> ::core::result::Result<S::Ok, S::Error> {
                    serializer.serialize_str(self.code())
                }
            }
        })
    }
}
