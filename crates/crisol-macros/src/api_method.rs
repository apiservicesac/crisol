use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Attribute, Expr, ImplItemFn, Lit, LitStr, Meta, Type, Visibility};

use crate::api_arguments::ApiArguments;
use crate::handler_name::HandlerName;
use crate::method_signature::MethodSignature;

/// A new model method declared with `#[api(...)]` inside `#[methods]`.
///
/// The user's body moves to a hidden `__crisol_original_<name>` function; the
/// public `<name>` dispatches through the inheritance chain, so calling it from
/// Rust runs every override, like Odoo.
pub(crate) struct ApiMethod {
    function: ImplItemFn,
    arguments: ApiArguments,
    signature: MethodSignature,
    handler: syn::Ident,
    self_type: Type,
}

impl ApiMethod {
    pub(crate) fn parse(
        mut function: ImplItemFn,
        attribute: &Attribute,
        self_type: &Type,
    ) -> syn::Result<Self> {
        let arguments = ApiArguments::parse(attribute)?;
        let signature = MethodSignature::parse_api(&function)?;
        let handler = HandlerName::of(self_type, &function.sig.ident)?;
        function
            .attrs
            .retain(|attribute| !attribute.path().is_ident(ApiArguments::ATTRIBUTE));
        Ok(Self {
            function,
            arguments,
            signature,
            handler,
            self_type: self_type.clone(),
        })
    }

    /// The hidden original and the public dispatching function.
    pub(crate) fn impl_items(&self) -> TokenStream {
        let name = &self.function.sig.ident;
        let method = name.to_string();
        let (documentation, other_attributes): (Vec<&Attribute>, Vec<&Attribute>) = self
            .function
            .attrs
            .iter()
            .partition(|attribute| attribute.path().is_ident("doc"));
        let mut original = self.function.clone();
        original.sig.ident = self.original_ident();
        original.vis = Visibility::Inherited;
        original.attrs = other_attributes.into_iter().cloned().collect();
        let [environment_type, records_type, arguments_type] =
            [0, 1, 2].map(|position| &self.signature.parameter_types[position]);
        let output = &self.function.sig.output;
        quote! {
            #[doc(hidden)]
            #original

            #(#documentation)*
            pub async fn #name(
                environment: #environment_type,
                records: #records_type,
                arguments: #arguments_type,
            ) #output {
                records.call(environment, #method, arguments).await
            }
        }
    }

    pub(crate) fn handler_tokens(&self) -> TokenStream {
        let handler = &self.handler;
        let self_type = &self.self_type;
        let original = self.original_ident();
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
                    _next: ::crisol_orm::NextMethod,
                ) -> ::crisol_core::BoxFuture<'a, ::std::result::Result<::serde_json::Value, ::crisol_orm::OrmError>> {
                    ::std::boxed::Box::pin(async move {
                        <#self_type>::#original(environment, records, arguments).await
                    })
                }
            }
        }
    }

    pub(crate) fn registration_tokens(&self) -> TokenStream {
        let handler = &self.handler;
        let method = self.function.sig.ident.to_string();
        let exposure = &self.arguments.exposure;
        let description = self.description();
        let permission = self
            .arguments
            .permission
            .as_ref()
            .map(|permission| quote! { .permission(#permission) });
        quote! {
            registry.method(
                Self::NAME,
                #method,
                ::crisol_orm::MethodDefinition::new(
                    ::std::sync::Arc::new(#handler),
                    ::crisol_orm::MethodExposure::#exposure,
                    #description,
                )#permission,
            );
        }
    }

    fn original_ident(&self) -> syn::Ident {
        format_ident!("__crisol_original_{}", self.function.sig.ident)
    }

    /// The `description` option, or else the function's doc comment.
    fn description(&self) -> LitStr {
        if let Some(description) = &self.arguments.description {
            return description.clone();
        }
        let lines: Vec<String> = self
            .function
            .attrs
            .iter()
            .filter_map(|attribute| match &attribute.meta {
                Meta::NameValue(name_value) if name_value.path.is_ident("doc") => {
                    match &name_value.value {
                        Expr::Lit(literal) => match &literal.lit {
                            Lit::Str(text) => Some(text.value().trim().to_owned()),
                            _ => None,
                        },
                        _ => None,
                    }
                }
                _ => None,
            })
            .filter(|line| !line.is_empty())
            .collect();
        LitStr::new(&lines.join(" "), self.function.sig.ident.span())
    }
}
