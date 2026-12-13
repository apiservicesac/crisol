use proc_macro2::TokenStream;
use quote::quote;

use crate::extend_arguments::ExtendArguments;
use crate::model_struct::ModelStruct;

pub(crate) struct ExtendExpansion;

impl ExtendExpansion {
    pub(crate) fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
        let fallback = ModelStruct::without_field_attributes(&item);
        Self::try_expand(arguments, item).unwrap_or_else(|error| {
            let error = error.into_compile_error();
            quote!(#fallback #error)
        })
    }

    fn try_expand(arguments: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
        let arguments = ExtendArguments::parse(arguments)?;
        let extension = ModelStruct::parse(item)?;
        let fields = extension.field_definitions()?;
        let field_constants = extension.field_constants();
        let typed_model = extension.typed_model_tokens(&arguments.model);
        let item = &extension.item;
        let ident = &item.ident;
        let model = &arguments.model;
        let inherit = arguments
            .inherit
            .iter()
            .map(|abstract_model| quote!(.inherit(#abstract_model)));
        let owner = arguments.owner.as_ref().map(|owner| quote!(.owner(#owner)));
        let company = arguments
            .company
            .as_ref()
            .map(|company| quote!(.company(#company)));
        Ok(quote! {
            #item

            impl #ident {
                pub const NAME: &'static str = #model;
                #field_constants

                pub fn extension() -> ::crisol_core::ModelExtension {
                    ::crisol_core::ModelExtension::new(#model)
                        #(#inherit)*
                        #owner
                        #company
                        #(.field(#fields))*
                }
            }

            #typed_model
        })
    }
}
