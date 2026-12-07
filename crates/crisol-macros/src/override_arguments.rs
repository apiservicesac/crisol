use syn::{Attribute, LitStr};

/// The arguments of `#[override_of("method")]` or
/// `#[override_of(model = "res.partner", method = "archive")]`.
pub(crate) struct OverrideArguments {
    /// The overridden model; `None` means the model of the `impl` block.
    pub model: Option<LitStr>,
    pub method: LitStr,
}

impl OverrideArguments {
    pub(crate) const ATTRIBUTE: &'static str = "override_of";

    pub(crate) fn parse(attribute: &Attribute) -> syn::Result<Self> {
        let mut model: Option<LitStr> = None;
        let mut method: Option<LitStr> = None;
        if let Ok(literal) = attribute.parse_args::<LitStr>() {
            method = Some(literal);
        } else {
            attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("model") {
                    model = Some(meta.value()?.parse()?);
                } else if meta.path.is_ident("method") {
                    method = Some(meta.value()?.parse()?);
                } else {
                    return Err(meta.error("unknown override option; expected `model` or `method`"));
                }
                Ok(())
            })?;
        }
        let method = method.ok_or_else(|| {
            syn::Error::new_spanned(
                attribute,
                "missing method: `#[override_of(\"action_confirm\")]`",
            )
        })?;
        Ok(Self { model, method })
    }
}
