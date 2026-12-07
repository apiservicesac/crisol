use proc_macro2::{Span, TokenStream};
use syn::LitStr;
use syn::parse::Parser;

/// The arguments of `#[module(manifest = "manifest.toml")]`: the manifest's
/// path, relative to the crate's folder.
pub(crate) struct ModuleArguments {
    pub(crate) manifest: LitStr,
}

impl ModuleArguments {
    pub(crate) fn parse(arguments: TokenStream) -> syn::Result<Self> {
        let mut manifest: Option<LitStr> = None;
        let parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("manifest") {
                manifest = Some(meta.value()?.parse()?);
                Ok(())
            } else {
                Err(meta.error("unknown module option; expected `manifest`"))
            }
        });
        parser.parse2(arguments)?;
        let manifest = manifest.ok_or_else(|| {
            syn::Error::new(
                Span::call_site(),
                "missing manifest: `#[module(manifest = \"manifest.toml\")]`",
            )
        })?;
        Ok(Self { manifest })
    }
}
