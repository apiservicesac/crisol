use proc_macro2::{Literal, TokenStream};
use quote::quote;
use syn::{Expr, ExprLit, ExprUnary, Lit, UnOp};

use crate::default_kind::DefaultKind;
use crate::dynamic_default::DynamicDefault;
use crate::field_type::FieldType;

pub(crate) struct FieldDefault {
    expression: Expr,
    kind: DefaultKind,
}

impl FieldDefault {
    pub(crate) fn parse(expression: Expr) -> syn::Result<Self> {
        let kind = match &expression {
            Expr::Call(call) if call.args.is_empty() => match &*call.func {
                Expr::Path(path) => path
                    .path
                    .get_ident()
                    .and_then(|name| DynamicDefault::parse(&name.to_string()))
                    .map(DefaultKind::Dynamic),
                _ => None,
            },
            Expr::Lit(literal) => Self::literal(&literal.lit, "")?,
            Expr::Unary(ExprUnary {
                op: UnOp::Neg(_),
                expr,
                ..
            }) => match &**expr {
                Expr::Lit(ExprLit {
                    lit: literal @ (Lit::Int(_) | Lit::Float(_)),
                    ..
                }) => Self::literal(literal, "-")?,
                _ => None,
            },
            Expr::Path(path) => Some(DefaultKind::Option(path.clone())),
            _ => None,
        };
        match kind {
            Some(kind) => Ok(Self { expression, kind }),
            None => Err(syn::Error::new_spanned(
                expression,
                "`default` must be a string, integer, float or boolean literal, an option of a \
                 selection, or one of `user()`, `company()`, `today()`, `now()`, `lang()`, `tz()`",
            )),
        }
    }

    fn literal(literal: &Lit, sign: &str) -> syn::Result<Option<DefaultKind>> {
        let out_of_range = || syn::Error::new_spanned(literal, "this number is out of range");
        Ok(match literal {
            Lit::Str(text) => Some(DefaultKind::Text(text.clone())),
            Lit::Bool(flag) => Some(DefaultKind::Boolean(flag.clone())),
            Lit::Int(number) => Some(DefaultKind::Integer(
                format!("{sign}{}", number.base10_digits())
                    .parse()
                    .map_err(|_| out_of_range())?,
            )),
            Lit::Float(number) => Some(DefaultKind::Float(
                format!("{sign}{}", number.base10_digits())
                    .parse()
                    .map_err(|_| out_of_range())?,
            )),
            _ => None,
        })
    }

    fn suits(&self, field_type: &FieldType) -> bool {
        match &self.kind {
            DefaultKind::Text(_) => matches!(field_type, FieldType::Char | FieldType::Html),
            DefaultKind::Boolean(_) => matches!(field_type, FieldType::Boolean),
            DefaultKind::Integer(_) => matches!(
                field_type,
                FieldType::Integer | FieldType::Float | FieldType::Monetary
            ),
            DefaultKind::Float(_) => matches!(field_type, FieldType::Float | FieldType::Monetary),
            DefaultKind::Option(_) => matches!(field_type, FieldType::Selection(_)),
            DefaultKind::Dynamic(dynamic) => dynamic.suits(field_type),
        }
    }

    pub(crate) fn builder_tokens(&self, field_type: &FieldType) -> syn::Result<TokenStream> {
        if !self.suits(field_type) {
            return Err(syn::Error::new_spanned(
                &self.expression,
                format!(
                    "this default does not suit a {} field",
                    field_type.type_name()
                ),
            ));
        }
        let value = match (&self.kind, field_type) {
            (DefaultKind::Dynamic(dynamic), _) => return Ok(dynamic.builder_tokens()),
            (DefaultKind::Text(text), _) => {
                quote!(::crisol_core::Value::Text(::std::string::String::from(#text)))
            }
            (DefaultKind::Boolean(flag), _) => quote!(::crisol_core::Value::Boolean(#flag)),
            (DefaultKind::Integer(number), _) => {
                let number = Literal::i64_suffixed(*number);
                quote!(::crisol_core::Value::Integer(#number))
            }
            (DefaultKind::Float(number), _) => {
                let number = Literal::f64_suffixed(*number);
                quote!(::crisol_core::Value::Float(#number))
            }
            (DefaultKind::Option(option), FieldType::Selection(selection)) => {
                quote!(<#selection as ::core::convert::Into<::crisol_core::Value>>::into(#option))
            }
            (DefaultKind::Option(option), _) => quote!(#option),
        };
        Ok(quote!(.default(#value)))
    }
}
