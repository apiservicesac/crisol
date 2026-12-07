use proc_macro2::TokenStream;
use quote::quote;
use syn::{ImplItem, ItemImpl};

use crate::api_arguments::ApiArguments;
use crate::api_method::ApiMethod;
use crate::constraint_arguments::ConstraintArguments;
use crate::constraint_method::ConstraintMethod;
use crate::override_arguments::OverrideArguments;
use crate::override_method::OverrideMethod;

/// Expands `#[methods]` on an `impl` block: dispatching functions, hidden
/// handler structs (methods, overrides and constraints) and `register_methods`.
pub(crate) struct MethodsExpansion;

impl MethodsExpansion {
    pub(crate) fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
        Self::try_expand(arguments, item).unwrap_or_else(syn::Error::into_compile_error)
    }

    fn try_expand(arguments: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
        if !arguments.is_empty() {
            return Err(syn::Error::new_spanned(
                arguments,
                "`#[methods]` takes no arguments",
            ));
        }
        let block: ItemImpl = syn::parse2(item)?;
        if let Some((path, _)) = &block.trait_ {
            return Err(syn::Error::new_spanned(
                path,
                "`#[methods]` goes on an inherent `impl StructName` block, not a trait impl",
            ));
        }
        if !block.generics.params.is_empty() {
            return Err(syn::Error::new_spanned(
                &block.generics,
                "`#[methods]` blocks cannot be generic",
            ));
        }
        let self_type = &block.self_ty;
        let mut items = Vec::with_capacity(block.items.len());
        let mut handlers = Vec::new();
        let mut registrations = Vec::new();
        let mut errors: Option<syn::Error> = None;
        for item in &block.items {
            let ImplItem::Fn(function) = item else {
                items.push(quote!(#item));
                continue;
            };
            let api = function
                .attrs
                .iter()
                .find(|attribute| attribute.path().is_ident(ApiArguments::ATTRIBUTE));
            let override_of = function
                .attrs
                .iter()
                .find(|attribute| attribute.path().is_ident(OverrideArguments::ATTRIBUTE));
            let constraint = function
                .attrs
                .iter()
                .find(|attribute| attribute.path().is_ident(ConstraintArguments::ATTRIBUTE));
            match (api, override_of, constraint) {
                (Some(_), Some(attribute), _)
                | (Some(_), _, Some(attribute))
                | (_, Some(_), Some(attribute)) => Self::collect(
                    &mut errors,
                    syn::Error::new_spanned(
                        attribute,
                        "a function is one of `#[api]`, `#[override_of]` or `#[constraint]`",
                    ),
                ),
                (None, None, Some(attribute)) => {
                    match ConstraintMethod::parse(function.clone(), attribute, self_type) {
                        Ok(method) => {
                            let function = &method.function;
                            items.push(quote!(#function));
                            handlers.push(method.handler_tokens());
                            registrations.push(method.registration_tokens());
                        }
                        Err(error) => Self::collect(&mut errors, error),
                    }
                }
                (Some(attribute), None, None) => {
                    match ApiMethod::parse(function.clone(), attribute, self_type) {
                        Ok(method) => {
                            items.push(method.impl_items());
                            handlers.push(method.handler_tokens());
                            registrations.push(method.registration_tokens());
                        }
                        Err(error) => Self::collect(&mut errors, error),
                    }
                }
                (None, Some(attribute), None) => {
                    match OverrideMethod::parse(function.clone(), attribute, self_type) {
                        Ok(method) => {
                            let function = &method.function;
                            items.push(quote!(#function));
                            handlers.push(method.handler_tokens());
                            registrations.push(method.registration_tokens());
                        }
                        Err(error) => Self::collect(&mut errors, error),
                    }
                }
                (None, None, None) => items.push(quote!(#item)),
            }
        }
        if let Some(error) = errors {
            return Err(error);
        }
        let attributes = &block.attrs;
        Ok(quote! {
            #(#attributes)*
            impl #self_type {
                #(#items)*
            }

            #(#handlers)*

            impl #self_type {
                /// Registers the methods and overrides of this block on the registry.
                pub fn register_methods(registry: &mut ::crisol_orm::RegistryBuilder) {
                    let _ = &registry;
                    #(#registrations)*
                }
            }
        })
    }

    fn collect(errors: &mut Option<syn::Error>, error: syn::Error) {
        match errors {
            Some(first) => first.combine(error),
            None => *errors = Some(error),
        }
    }
}
