use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{ImplItem, ItemImpl, parse_quote};

use crate::module_arguments::ModuleArguments;
use crate::module_files::ModuleFiles;

/// Expands `#[module(manifest = "manifest.toml")]` on a module's
/// `impl Module`: the manifest, data files, renamed identifiers and
/// translation files come from the manifest and the module's folder, so
/// `manifest.toml` is the one place they are declared. The impl keeps
/// `register` (and `code_terms`); the type gains `NAME`.
pub(crate) struct ModuleExpansion;

impl ModuleExpansion {
    pub(crate) fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
        Self::try_expand(arguments, item).unwrap_or_else(syn::Error::into_compile_error)
    }

    fn try_expand(arguments: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
        let arguments = ModuleArguments::parse(arguments)?;
        let mut block: ItemImpl = syn::parse2(item)?;
        let files = ModuleFiles::read(&arguments.manifest.value(), arguments.manifest.span())?;
        for generated in [
            "manifest",
            "data_files",
            "renamed_identifiers",
            "translation_files",
        ] {
            if block.items.iter().any(
                |item| matches!(item, ImplItem::Fn(function) if function.sig.ident == generated),
            ) {
                return Err(syn::Error::new(
                    block.span(),
                    format!("`{generated}` comes from the manifest; remove it from the impl"),
                ));
            }
        }
        let manifest = files.manifest_tokens();
        let data = files.data_file_tokens(files.data());
        let renamed = files.data_file_tokens(files.renamed_identifiers());
        let translations = files.translation_tokens()?;
        block.items.push(parse_quote! {
            fn manifest(&self) -> ::crisol_core::ModuleManifest {
                #manifest
            }
        });
        block.items.push(parse_quote! {
            fn data_files(&self) -> ::std::vec::Vec<::crisol_orm::ModuleDataFile> {
                #data
            }
        });
        block.items.push(parse_quote! {
            fn renamed_identifiers(&self) -> ::std::vec::Vec<::crisol_orm::ModuleDataFile> {
                #renamed
            }
        });
        block.items.push(parse_quote! {
            fn translation_files(&self) -> ::std::vec::Vec<::crisol_orm::ModuleTranslationFile> {
                #translations
            }
        });
        let self_type = &block.self_ty;
        let name = files.name();
        let dependency = files.manifest_dependency();
        Ok(quote! {
            impl #self_type {
                /// The module's technical name, from its manifest.
                pub const NAME: &'static str = #name;
            }

            #dependency

            #block
        })
    }
}
