use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, ImplItemFn, Type};

use crate::handler_name::HandlerName;
use crate::method_signature::MethodSignature;
use crate::override_arguments::OverrideArguments;

/// An override declared with `#[override_of(...)]` inside `#[methods]`.
/// The function stays as written; `next` is Odoo's `super()`.
pub(crate) struct OverrideMethod {
    pub function: ImplItemFn,
    arguments: OverrideArguments,
    signature: MethodSignature,
    handler: syn::Ident,
    self_type: Type,
}

impl OverrideMethod {
    pub(crate) fn parse(
        mut function: ImplItemFn,
        attribute: &Attribute,
        self_type: &Type,
    ) -> syn::Result<Self> {
        let arguments = OverrideArguments::parse(attribute)?;
        let signature = MethodSignature::parse_override(&function)?;
        let handler = HandlerName::of(self_type, &function.sig.ident)?;
        function
            .attrs
            .retain(|attribute| !attribute.path().is_ident(OverrideArguments::ATTRIBUTE));
        Ok(Self {
            function,
            arguments,
            signature,
            handler,
            self_type: self_type.clone(),
        })
    }

    pub(crate) fn handler_tokens(&self) -> TokenStream {
        let handler = &self.handler;
        let self_type = &self.self_type;
        let function = &self.function.sig.ident;
        let arguments_type = self.signature.arguments_type();
        quote! {
            #[doc(hidden)]
            struct #handler;

            impl ::crisol_orm::MethodHandler for #handler {
                fn call<'a>(
                    &'a self,
                    environment: &'a mut ::crisol_orm::Environment,
                    records: ::crisol_orm::RecordSet,
                    arguments: #arguments_type,
                    next: ::crisol_orm::NextMethod,
                ) -> ::crisol_core::BoxFuture<'a, ::std::result::Result<::serde_json::Value, ::crisol_orm::OrmError>> {
                    ::std::boxed::Box::pin(async move {
                        <#self_type>::#function(environment, records, arguments, next).await
                    })
                }
            }
        }
    }

    pub(crate) fn registration_tokens(&self) -> TokenStream {
        let handler = &self.handler;
        let method = &self.arguments.method;
        let model = match &self.arguments.model {
            Some(model) => quote!(#model),
            None => quote!(Self::NAME),
        };
        quote! {
            registry.override_method(#model, #method, ::std::sync::Arc::new(#handler));
        }
    }
}
