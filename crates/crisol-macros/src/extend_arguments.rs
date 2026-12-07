use proc_macro2::{Span, TokenStream};
use syn::LitStr;
use syn::parse::Parser;

/// The arguments of `#[extend(model = "res.partner", inherit = "mail.thread")]`;
/// `inherit` may repeat.
pub(crate) struct ExtendArguments {
    pub model: LitStr,
    /// Abstract models the extended model takes from now on.
    pub inherit: Vec<LitStr>,
}

impl ExtendArguments {
    pub(crate) fn parse(arguments: TokenStream) -> syn::Result<Self> {
        let mut model: Option<LitStr> = None;
        let mut inherit: Vec<LitStr> = Vec::new();
        let parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("model") {
                model = Some(meta.value()?.parse()?);
                Ok(())
            } else if meta.path.is_ident("inherit") {
                inherit.push(meta.value()?.parse()?);
                Ok(())
            } else {
                Err(meta.error("unknown extend option; expected `model` or `inherit`"))
            }
        });
        parser.parse2(arguments)?;
        let model = model.ok_or_else(|| {
            syn::Error::new(
                Span::call_site(),
                "missing extended model: `#[extend(model = \"sale.order\")]`",
            )
        })?;
        Ok(Self { model, inherit })
    }
}
