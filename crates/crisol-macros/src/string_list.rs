use syn::parse::ParseStream;
use syn::{Expr, ExprArray, Lit, LitStr};

/// Parses the bracketed string lists of field options:
/// `["a", "b"]` and `[("draft", "Quotation"), ("sale", "Sales order")]`.
pub(crate) struct StringList;

impl StringList {
    pub(crate) fn parse_strings(input: ParseStream) -> syn::Result<Vec<LitStr>> {
        let array: ExprArray = input.parse()?;
        array.elems.iter().map(Self::string_literal).collect()
    }

    pub(crate) fn parse_pairs(input: ParseStream) -> syn::Result<Vec<(LitStr, LitStr)>> {
        let array: ExprArray = input.parse()?;
        array
            .elems
            .iter()
            .map(|element| match element {
                Expr::Tuple(tuple) if tuple.elems.len() == 2 => Ok((
                    Self::string_literal(&tuple.elems[0])?,
                    Self::string_literal(&tuple.elems[1])?,
                )),
                other => Err(syn::Error::new_spanned(
                    other,
                    "expected a `(\"value\", \"Label\")` pair",
                )),
            })
            .collect()
    }

    fn string_literal(expression: &Expr) -> syn::Result<LitStr> {
        match expression {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Ok(text.clone()),
                other => Err(syn::Error::new_spanned(other, "expected a string literal")),
            },
            other => Err(syn::Error::new_spanned(other, "expected a string literal")),
        }
    }
}
