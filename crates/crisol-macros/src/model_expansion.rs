use proc_macro2::TokenStream;
use quote::quote;

use syn::LitStr;

use crate::model_arguments::ModelArguments;
use crate::model_struct::ModelStruct;

/// Expands `#[model(...)]`: the struct, its `ModelDefinition`, `ModelName` and `TypedModel`.
pub(crate) struct ModelExpansion;

impl ModelExpansion {
    const DEFAULT_PARENT_NAME: &'static str = "parent_id";

    pub(crate) fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
        let fallback = ModelStruct::without_field_attributes(&item);
        Self::try_expand(arguments, item).unwrap_or_else(|error| {
            let error = error.into_compile_error();
            quote!(#fallback #error)
        })
    }

    /// Checks the model options against the declared fields.
    fn validate(arguments: &ModelArguments, model: &ModelStruct) -> syn::Result<()> {
        for delegation in &arguments.inherits {
            if let Some(link) = model.field(&delegation.link_field)
                && link.many2one_target().is_none()
            {
                return Err(syn::Error::new_spanned(
                    &delegation.literal,
                    format!(
                        "the delegation link `{}` must be a `Many2one<..>` to the parent",
                        delegation.link_field
                    ),
                ));
            }
        }
        if let Some(span) = arguments.parent_store {
            let parent_name = arguments
                .parent_name
                .as_ref()
                .map_or_else(|| Self::DEFAULT_PARENT_NAME.to_owned(), LitStr::value);
            let own_type = model.item.ident.to_string();
            let points_to_itself = model
                .field(&parent_name)
                .and_then(|field| field.many2one_target())
                .is_some_and(|target| target == own_type || target == "Self");
            if !points_to_itself {
                return Err(syn::Error::new(
                    span,
                    format!(
                        "`parent_store` needs a field `{parent_name}: Option<Many2one<{own_type}>>`"
                    ),
                ));
            }
        }
        if let Some(rec_name) = &arguments.rec_name
            && arguments.inherits.is_empty()
            && model.field(&rec_name.value()).is_none()
        {
            return Err(syn::Error::new_spanned(
                rec_name,
                format!(
                    "`rec_name` must name a field of the struct, `{}` is not one",
                    rec_name.value()
                ),
            ));
        }
        Ok(())
    }

    fn try_expand(arguments: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
        let arguments = ModelArguments::parse(arguments)?;
        let model = ModelStruct::parse(item)?;
        Self::validate(&arguments, &model)?;
        let fields = model.field_definitions()?;
        let typed_model = model.typed_model_tokens(&arguments.name);
        let item = &model.item;
        let ident = &item.ident;
        let name = &arguments.name;
        let description = &arguments.description;
        let order = arguments.order.as_ref().map(|order| quote!(.order(#order)));
        let unique = arguments.unique.iter().map(|group| {
            let names: Vec<String> = group
                .value()
                .split(',')
                .map(|name| name.trim().to_owned())
                .collect();
            quote!(.unique(&[#(#names),*]))
        });
        let inherits = arguments.inherits.iter().map(|delegation| {
            let (parent, link) = (&delegation.parent_model, &delegation.link_field);
            quote!(.inherits(#parent, #link))
        });
        let parent_store = arguments.parent_store.map(|_| quote!(.parent_store()));
        let parent_name = arguments
            .parent_name
            .as_ref()
            .map(|parent_name| quote!(.parent_name(#parent_name)));
        let rec_name = arguments
            .rec_name
            .as_ref()
            .map(|rec_name| quote!(.rec_name(#rec_name)));
        let owner = arguments.owner.as_ref().map(|owner| quote!(.owner(#owner)));
        let transient = arguments.transient.map(|_| quote!(.transient()));
        let unaudited = arguments.unaudited.map(|_| quote!(.unaudited()));
        let abstract_model = arguments.abstract_model.map(|_| quote!(.abstract_model()));
        let inherit = arguments
            .inherit
            .iter()
            .map(|abstract_model| quote!(.inherit(#abstract_model)));
        let checks = arguments.checks.iter().map(|check| {
            let (check_name, sql, message) = (&check.name, &check.sql, &check.message);
            quote!(.check(#check_name, #sql, #message))
        });
        let table = name.value().replace('.', "_");
        Ok(quote! {
            #item

            impl #ident {
                /// The technical name of the model.
                pub const NAME: &'static str = #name;
                /// The model's table.
                pub const TABLE: &'static str = #table;

                /// The model as declared by this struct.
                pub fn definition() -> ::crisol_core::ModelDefinition {
                    ::crisol_core::ModelDefinition::new(#name, #description)
                        #order
                        #(#unique)*
                        #(#inherits)*
                        #parent_store
                        #parent_name
                        #rec_name
                        #owner
                        #transient
                        #unaudited
                        #abstract_model
                        #(#inherit)*
                        #(#checks)*
                        #(.field(#fields))*
                }
            }

            impl ::crisol_core::typed::ModelName for #ident {
                const NAME: &'static str = #name;
            }

            #typed_model
        })
    }
}
