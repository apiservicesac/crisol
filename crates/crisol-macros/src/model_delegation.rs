use syn::{Expr, ExprLit, ExprTuple, Lit, LitStr};

pub(crate) struct ModelDelegation {
    pub parent_model: Expr,
    pub link_field: String,
    pub source: Expr,
}

impl ModelDelegation {
    pub(crate) fn parse(source: Expr) -> syn::Result<Self> {
        let invalid = || {
            syn::Error::new_spanned(
                &source,
                "`inherits` takes (Parent::NAME, \"link_field\") or \"parent.model:link_field\"",
            )
        };
        let (parent_model, link_field) = match &source {
            Expr::Tuple(ExprTuple { elems, .. }) if elems.len() == 2 => {
                let Expr::Lit(ExprLit {
                    lit: Lit::Str(link),
                    ..
                }) = &elems[1]
                else {
                    return Err(invalid());
                };
                (elems[0].clone(), link.value())
            }
            Expr::Lit(ExprLit {
                lit: Lit::Str(literal),
                ..
            }) => {
                let value = literal.value();
                let (parent, link) = value.split_once(':').ok_or_else(invalid)?;
                let parent = LitStr::new(parent.trim(), literal.span());
                (syn::parse_quote!(#parent), link.trim().to_owned())
            }
            _ => return Err(invalid()),
        };
        if link_field.is_empty() || link_field.contains('.') {
            return Err(invalid());
        }
        Ok(Self {
            parent_model,
            link_field,
            source,
        })
    }
}
