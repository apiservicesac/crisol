use syn::LitStr;
use syn::meta::ParseNestedMeta;

/// One `check(name = "..", sql = "..", message = "..")` of `#[model]`: a SQL
/// `CHECK` constraint reported as a validation error with `message`.
pub(crate) struct ModelCheck {
    pub name: LitStr,
    pub sql: LitStr,
    pub message: LitStr,
}

impl ModelCheck {
    pub(crate) fn parse(meta: &ParseNestedMeta) -> syn::Result<Self> {
        let mut name: Option<LitStr> = None;
        let mut sql: Option<LitStr> = None;
        let mut message: Option<LitStr> = None;
        meta.parse_nested_meta(|option| {
            if option.path.is_ident("name") {
                name = Some(option.value()?.parse()?);
            } else if option.path.is_ident("sql") {
                sql = Some(option.value()?.parse()?);
            } else if option.path.is_ident("message") {
                message = Some(option.value()?.parse()?);
            } else {
                return Err(
                    option.error("unknown check option; expected `name`, `sql` or `message`")
                );
            }
            Ok(())
        })?;
        let missing = |option: &str| {
            meta.error(format!(
                "`check` needs `{option}`: check(name = \"positive_price\", sql = \"price >= 0\", message = \"..\")"
            ))
        };
        let name = name.ok_or_else(|| missing("name"))?;
        let valid_name = name.value().chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        });
        if name.value().is_empty() || !valid_name {
            return Err(syn::Error::new_spanned(
                &name,
                "a check name uses lowercase letters, digits and `_`",
            ));
        }
        Ok(Self {
            name,
            sql: sql.ok_or_else(|| missing("sql"))?,
            message: message.ok_or_else(|| missing("message"))?,
        })
    }
}
