use std::path::{Path, PathBuf};

use crisol_core::ModuleManifest;
use proc_macro2::{Span, TokenStream};
use quote::quote;

/// What `#[module]` reads at compile time from the module's folder: its
/// manifest and the translation files of `i18n/` and `i18n_extra/`.
pub(crate) struct ModuleFiles {
    folder: PathBuf,
    manifest_path: String,
    manifest: ModuleManifest,
}

impl ModuleFiles {
    pub(crate) const TRANSLATION_FOLDERS: [&'static str; 2] = ["i18n", "i18n_extra"];

    pub(crate) fn read(manifest_path: &str, span: Span) -> syn::Result<Self> {
        let folder = std::env::var("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .map_err(|_| syn::Error::new(span, "CARGO_MANIFEST_DIR is not set"))?;
        let content = std::fs::read_to_string(folder.join(manifest_path)).map_err(|error| {
            syn::Error::new(span, format!("cannot read {manifest_path}: {error}"))
        })?;
        let manifest = ModuleManifest::from_toml(&content)
            .map_err(|error| syn::Error::new(span, format!("{manifest_path}: {error}")))?;
        for path in manifest.data.iter().chain(&manifest.renamed_identifiers) {
            if !folder.join(path).is_file() {
                return Err(syn::Error::new(
                    span,
                    format!("{manifest_path} lists {path}, which does not exist"),
                ));
            }
        }
        Ok(Self {
            folder,
            manifest_path: manifest_path.to_owned(),
            manifest,
        })
    }

    pub(crate) fn name(&self) -> &str {
        &self.manifest.name
    }

    /// `ModuleManifest { .. }` with the manifest's values.
    pub(crate) fn manifest_tokens(&self) -> TokenStream {
        let ModuleManifest {
            name,
            version,
            summary,
            depends,
            auto_install,
            shortdesc,
            description,
            author,
            website,
            category,
            license,
            application,
            icon,
            data,
            renamed_identifiers,
        } = &self.manifest;
        quote! {
            ::crisol_core::ModuleManifest {
                name: #name.to_owned(),
                version: #version.to_owned(),
                summary: #summary.to_owned(),
                depends: ::std::vec![#(#depends.to_owned()),*],
                auto_install: #auto_install,
                shortdesc: #shortdesc.to_owned(),
                description: #description.to_owned(),
                author: #author.to_owned(),
                website: #website.to_owned(),
                category: #category.to_owned(),
                license: #license.to_owned(),
                application: #application,
                icon: #icon.to_owned(),
                data: ::std::vec![#(#data.to_owned()),*],
                renamed_identifiers: ::std::vec![#(#renamed_identifiers.to_owned()),*],
            }
        }
    }

    /// The manifest file itself, so that changing it rebuilds the module.
    pub(crate) fn manifest_dependency(&self) -> TokenStream {
        let path = self.absolute(&self.manifest_path);
        quote! { const _: &str = ::core::include_str!(#path); }
    }

    /// `ModuleDataFile`s embedding the given files.
    pub(crate) fn data_file_tokens(&self, paths: &[String]) -> TokenStream {
        let files = paths.iter().map(|path| {
            let absolute = self.absolute(path);
            quote! { ::crisol_orm::ModuleDataFile::new(#path, ::core::include_str!(#absolute)) }
        });
        quote! { ::std::vec![#(#files),*] }
    }

    pub(crate) fn data(&self) -> &[String] {
        &self.manifest.data
    }

    pub(crate) fn renamed_identifiers(&self) -> &[String] {
        &self.manifest.renamed_identifiers
    }

    /// `ModuleTranslationFile`s of every `.po` and `.pot` file of the
    /// translation folders, sorted by path, as declarative modules find them.
    pub(crate) fn translation_tokens(&self) -> syn::Result<TokenStream> {
        let mut paths = Vec::new();
        for folder in Self::TRANSLATION_FOLDERS {
            let Ok(entries) = std::fs::read_dir(self.folder.join(folder)) else {
                continue;
            };
            for entry in entries.filter_map(Result::ok) {
                let Some(file_name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if Path::new(&file_name)
                    .extension()
                    .is_some_and(|extension| extension == "po" || extension == "pot")
                {
                    paths.push(format!("{folder}/{file_name}"));
                }
            }
        }
        paths.sort();
        let files = paths.iter().map(|path| {
            let absolute = self.absolute(path);
            quote! { ::crisol_orm::ModuleTranslationFile::new(#path, ::core::include_str!(#absolute)) }
        });
        Ok(quote! { ::std::vec![#(#files),*] })
    }

    fn absolute(&self, path: &str) -> String {
        self.folder.join(path).display().to_string()
    }
}
