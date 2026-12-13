use proc_macro2::{Span, TokenStream};
use syn::parse::Parser;
use syn::{Expr, LitStr};

pub(crate) struct ExtendArguments {
    pub model: Expr,
    pub inherit: Vec<Expr>,
    pub owner: Option<LitStr>,
    pub company: Option<LitStr>,
}

impl ExtendArguments {
    pub(crate) fn parse(arguments: TokenStream) -> syn::Result<Self> {
        let mut model: Option<Expr> = None;
        let mut inherit: Vec<Expr> = Vec::new();
        let mut owner: Option<LitStr> = None;
        let mut company: Option<LitStr> = None;
        let parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("model") {
                model = Some(meta.value()?.parse()?);
                Ok(())
            } else if meta.path.is_ident("inherit") {
                inherit.push(meta.value()?.parse()?);
                Ok(())
            } else if meta.path.is_ident("owner") {
                owner = Some(meta.value()?.parse()?);
                Ok(())
            } else if meta.path.is_ident("company") {
                company = Some(meta.value()?.parse()?);
                Ok(())
            } else {
                Err(meta.error(
                    "unknown extend option; expected `model`, `inherit`, `owner` or `company`",
                ))
            }
        });
        parser.parse2(arguments)?;
        let model = model.ok_or_else(|| {
            syn::Error::new(
                Span::call_site(),
                "missing extended model: `#[extend(model = SaleOrder::NAME)]`",
            )
        })?;
        Ok(Self {
            model,
            inherit,
            owner,
            company,
        })
    }
}
