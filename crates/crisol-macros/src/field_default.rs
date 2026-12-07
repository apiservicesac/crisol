use proc_macro2::{Literal, TokenStream};
use quote::quote;
use syn::{Expr, Lit, UnOp};

use crate::field_type::FieldType;

/// The value of `#[field(default = ..)]`: a string, integer, float or
/// boolean literal, or a value taken from the environment at create:
/// `user()`, `company()` (many2one fields), `today()` (dates), `lang()`,
/// `tz()` (texts) or `now()`
/// (datetimes).
pub(crate) struct FieldDefault {
    expression: Expr,
    literal: Option<Lit>,
    dynamic: Option<String>,
    negative: bool,
}

impl FieldDefault {
    const DYNAMIC_DEFAULTS: [&'static str; 6] = ["user", "company", "today", "now", "lang", "tz"];

    pub(crate) fn parse(expression: Expr) -> syn::Result<Self> {
        if let Expr::Call(call) = &expression {
            let name = match &*call.func {
                Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
                _ => None,
            };
            return match name {
                Some(name)
                    if call.args.is_empty() && Self::DYNAMIC_DEFAULTS.contains(&name.as_str()) =>
                {
                    Ok(Self {
                        literal: None,
                        dynamic: Some(name),
                        negative: false,
                        expression,
                    })
                }
                _ => Err(Self::not_a_default(&expression)),
            };
        }
        let (literal, negative) = match &expression {
            Expr::Lit(literal) => (literal.lit.clone(), false),
            Expr::Unary(unary) if matches!(unary.op, UnOp::Neg(_)) => match &*unary.expr {
                Expr::Lit(literal) if matches!(literal.lit, Lit::Int(_) | Lit::Float(_)) => {
                    (literal.lit.clone(), true)
                }
                _ => return Err(Self::not_a_default(&expression)),
            },
            _ => return Err(Self::not_a_default(&expression)),
        };
        if !matches!(
            literal,
            Lit::Str(_) | Lit::Int(_) | Lit::Float(_) | Lit::Bool(_)
        ) {
            return Err(Self::not_a_default(&expression));
        }
        Ok(Self {
            expression,
            literal: Some(literal),
            dynamic: None,
            negative,
        })
    }

    /// Checks that the default suits the field and returns the builder call:
    /// `.default(value)` or `.default_today()` and the like.
    pub(crate) fn builder_tokens(
        &self,
        field_type: &FieldType,
        is_textual: bool,
    ) -> syn::Result<TokenStream> {
        if let Some(dynamic) = &self.dynamic {
            return self.dynamic_tokens(dynamic, field_type);
        }
        let Some(literal) = &self.literal else {
            return Err(Self::not_a_default(&self.expression));
        };
        let accepted = match literal {
            Lit::Str(_) => is_textual,
            Lit::Bool(_) => matches!(field_type, FieldType::Boolean),
            Lit::Int(_) => matches!(
                field_type,
                FieldType::Integer | FieldType::Float | FieldType::Monetary
            ),
            Lit::Float(_) => matches!(field_type, FieldType::Float | FieldType::Monetary),
            _ => false,
        };
        if !accepted {
            return Err(self.unsuitable(field_type));
        }
        let value = match literal {
            Lit::Int(number) => {
                let number = number.base10_parse::<i64>()?;
                let number = Literal::i64_suffixed(if self.negative { -number } else { number });
                quote!(::crisol_core::Value::Integer(#number))
            }
            Lit::Float(number) => {
                let number = number.base10_parse::<f64>()?;
                let number = Literal::f64_suffixed(if self.negative { -number } else { number });
                quote!(::crisol_core::Value::Float(#number))
            }
            Lit::Str(text) => {
                quote!(::crisol_core::Value::Text(::std::string::String::from(#text)))
            }
            other => quote!(::crisol_core::Value::Boolean(#other)),
        };
        Ok(quote!(.default(#value)))
    }

    fn dynamic_tokens(&self, dynamic: &str, field_type: &FieldType) -> syn::Result<TokenStream> {
        let (accepted, call) = match dynamic {
            "user" => (
                matches!(field_type, FieldType::Many2one(_)),
                quote!(.default_user()),
            ),
            "company" => (
                matches!(field_type, FieldType::Many2one(_)),
                quote!(.default_company()),
            ),
            "today" => (
                matches!(field_type, FieldType::Date),
                quote!(.default_today()),
            ),
            "lang" => (
                matches!(field_type, FieldType::Char),
                quote!(.default_language()),
            ),
            "tz" => (
                matches!(field_type, FieldType::Char),
                quote!(.default_timezone()),
            ),
            _ => (
                matches!(field_type, FieldType::DateTime),
                quote!(.default_now()),
            ),
        };
        if accepted {
            Ok(call)
        } else {
            Err(self.unsuitable(field_type))
        }
    }

    fn unsuitable(&self, field_type: &FieldType) -> syn::Error {
        syn::Error::new_spanned(
            &self.expression,
            format!(
                "this default does not suit a {} field",
                field_type.type_name()
            ),
        )
    }

    fn not_a_default(expression: &Expr) -> syn::Error {
        syn::Error::new_spanned(
            expression,
            "`default` must be a string, integer, float or boolean literal, \
             or one of `user()`, `company()`, `today()`, `now()`, `lang()`, `tz()`",
        )
    }
}
