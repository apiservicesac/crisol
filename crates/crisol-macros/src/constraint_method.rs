use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, FnArg, ImplItemFn, ReturnType, Type};

use crate::constraint_arguments::ConstraintArguments;
use crate::handler_name::HandlerName;

/// A model constraint declared with `#[constraint(fields = [..])]` inside
/// `#[methods]`: `fn check(records: &[FieldValues]) -> Result<(), UserMessage>`,
/// run after create and write in the same transaction.
pub(crate) struct ConstraintMethod {
    pub function: ImplItemFn,
    arguments: ConstraintArguments,
    handler: syn::Ident,
    self_type: Type,
}

impl ConstraintMethod {
    const SIGNATURE: &'static str = "fn name(records: &[FieldValues]) -> Result<(), UserMessage>";

    pub(crate) fn parse(
        mut function: ImplItemFn,
        attribute: &Attribute,
        self_type: &Type,
    ) -> syn::Result<Self> {
        let arguments = ConstraintArguments::parse(attribute)?;
        Self::check_signature(&function)?;
        let handler = HandlerName::of(self_type, &function.sig.ident)?;
        function
            .attrs
            .retain(|attribute| !attribute.path().is_ident(ConstraintArguments::ATTRIBUTE));
        Ok(Self {
            function,
            arguments,
            handler,
            self_type: self_type.clone(),
        })
    }

    pub(crate) fn handler_tokens(&self) -> TokenStream {
        let handler = &self.handler;
        let self_type = &self.self_type;
        let function = &self.function.sig.ident;
        quote! {
            #[doc(hidden)]
            struct #handler;

            impl ::crisol_core::ModelConstraint for #handler {
                fn check(
                    &self,
                    records: &[::crisol_core::FieldValues],
                ) -> ::core::result::Result<(), ::crisol_core::UserMessage> {
                    <#self_type>::#function(records)
                }
            }
        }
    }

    pub(crate) fn registration_tokens(&self) -> TokenStream {
        let handler = &self.handler;
        let name = self.function.sig.ident.to_string();
        let fields = &self.arguments.fields;
        quote! {
            registry.constraint(
                Self::NAME,
                ::crisol_core::ConstraintDefinition::new(
                    #name,
                    &[#(#fields),*],
                    ::std::sync::Arc::new(#handler),
                ),
            );
        }
    }

    fn check_signature(function: &ImplItemFn) -> syn::Result<()> {
        let signature = &function.sig;
        let mismatch = |spanned: &dyn quote::ToTokens, problem: &str| {
            syn::Error::new_spanned(
                spanned,
                format!("{problem}; expected `{}`", Self::SIGNATURE),
            )
        };
        if let Some(asyncness) = &signature.asyncness {
            return Err(mismatch(asyncness, "constraints are not `async`"));
        }
        if !signature.generics.params.is_empty() {
            return Err(mismatch(
                &signature.generics,
                "constraints cannot be generic",
            ));
        }
        if matches!(signature.output, ReturnType::Default) {
            return Err(mismatch(
                &signature.ident,
                "constraints must return a `Result`",
            ));
        }
        match signature.inputs.first() {
            Some(FnArg::Typed(_)) if signature.inputs.len() == 1 => Ok(()),
            Some(FnArg::Receiver(receiver)) => Err(mismatch(
                receiver,
                "constraints are associated functions without `self`",
            )),
            _ => Err(mismatch(
                &signature.inputs,
                "constraints take exactly the records",
            )),
        }
    }
}
