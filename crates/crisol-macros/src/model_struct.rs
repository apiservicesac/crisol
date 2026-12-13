use proc_macro2::TokenStream;
use quote::quote;
use syn::{Fields, ItemStruct};

use crate::field_options::FieldOptions;
use crate::model_field::ModelField;

pub(crate) struct ModelStruct {
    pub item: ItemStruct,
    fields: Vec<ModelField>,
}

impl ModelStruct {
    pub(crate) fn parse(item: TokenStream) -> syn::Result<Self> {
        let mut item: ItemStruct = syn::parse2(item)?;
        if !item.generics.params.is_empty() {
            return Err(syn::Error::new_spanned(
                &item.generics,
                "model structs cannot be generic",
            ));
        }
        let Fields::Named(named) = &mut item.fields else {
            return Err(syn::Error::new_spanned(
                &item.ident,
                "model structs need named fields: `struct SaleOrder { name: String }`",
            ));
        };
        let mut fields = Vec::with_capacity(named.named.len());
        let mut errors: Option<syn::Error> = None;
        for field in named.named.iter_mut() {
            match ModelField::parse(field) {
                Ok(model_field) => fields.push(model_field),
                Err(error) => match &mut errors {
                    Some(first) => first.combine(error),
                    None => errors = Some(error),
                },
            }
            field
                .attrs
                .retain(|attribute| !attribute.path().is_ident(FieldOptions::ATTRIBUTE));
        }
        if let Some(error) = errors {
            return Err(error);
        }
        Ok(Self { item, fields })
    }

    pub(crate) fn without_field_attributes(item: &TokenStream) -> TokenStream {
        let Ok(mut item) = syn::parse2::<ItemStruct>(item.clone()) else {
            return TokenStream::new();
        };
        for field in item.fields.iter_mut() {
            field
                .attrs
                .retain(|attribute| !attribute.path().is_ident(FieldOptions::ATTRIBUTE));
        }
        quote!(#item)
    }

    pub(crate) fn field(&self, name: &str) -> Option<&ModelField> {
        self.fields.iter().find(|field| field.name() == name)
    }

    pub(crate) fn field_definitions(&self) -> syn::Result<Vec<TokenStream>> {
        self.fields
            .iter()
            .filter(|field| !field.is_id())
            .map(ModelField::definition_tokens)
            .collect()
    }

    pub(crate) fn field_constants(&self) -> TokenStream {
        let constants = self
            .fields
            .iter()
            .filter(|field| !field.is_id())
            .map(|field| {
                let name = field.name();
                let constant = syn::Ident::new(
                    &format!("FIELD_{}", name.to_uppercase()),
                    field.ident.span(),
                );
                quote!(pub const #constant: &'static str = #name;)
            });
        quote!(#(#constants)*)
    }

    pub(crate) fn typed_model_tokens(&self, model: &impl quote::ToTokens) -> TokenStream {
        let ident = &self.item.ident;
        let names: Vec<String> = self.fields.iter().map(ModelField::name).collect();
        let idents = self.fields.iter().map(|field| &field.ident);
        quote! {
            impl ::crisol_core::typed::TypedModel for #ident {
                const MODEL: &'static str = #model;
                const FIELD_NAMES: &'static [&'static str] = &[#(#names),*];

                fn from_values(
                    values: &::crisol_core::FieldValues,
                ) -> ::core::result::Result<Self, ::crisol_core::CrisolError> {
                    ::core::result::Result::Ok(Self {
                        #(#idents: ::crisol_core::typed::FieldReader::read(values, #model, #names)?,)*
                    })
                }
            }
        }
    }
}
