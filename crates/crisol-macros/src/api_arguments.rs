use proc_macro2::{Ident, Span};
use syn::{Attribute, LitStr};

/// The arguments of `#[api(read|write|private, description = "..", permission = "model.operation")]`.
pub(crate) struct ApiArguments {
    /// The `MethodExposure` variant.
    pub exposure: Ident,
    pub description: Option<LitStr>,
    /// The named permission that guards the method (`sale.order.confirm`).
    pub permission: Option<LitStr>,
}

impl ApiArguments {
    pub(crate) const ATTRIBUTE: &'static str = "api";

    const EXPOSURES: [(&'static str, &'static str); 3] =
        [("read", "Read"), ("write", "Write"), ("private", "Private")];

    pub(crate) fn parse(attribute: &Attribute) -> syn::Result<Self> {
        let mut exposure: Option<Ident> = None;
        let mut description: Option<LitStr> = None;
        let mut permission: Option<LitStr> = None;
        attribute.parse_nested_meta(|meta| {
            if meta.path.is_ident("description") {
                description = Some(meta.value()?.parse()?);
                return Ok(());
            }
            if meta.path.is_ident("permission") {
                let name: LitStr = meta.value()?.parse()?;
                if name.value().split('.').count() < 2
                    || name.value().split('.').any(str::is_empty)
                {
                    return Err(syn::Error::new_spanned(
                        &name,
                        "a permission is named `<model>.<operation>`, e.g. `sale.order.confirm`",
                    ));
                }
                permission = Some(name);
                return Ok(());
            }
            let variant = Self::EXPOSURES
                .iter()
                .find(|(name, _)| meta.path.is_ident(name))
                .map(|(_, variant)| *variant)
                .ok_or_else(|| {
                    meta.error(
                        "unknown api option; expected `read`, `write`, `private`, `description` or `permission`",
                    )
                })?;
            if exposure.is_some() {
                return Err(meta.error("the exposure is already set"));
            }
            exposure = Some(Ident::new(variant, Span::call_site()));
            Ok(())
        })?;
        let exposure = exposure.ok_or_else(|| {
            syn::Error::new_spanned(
                attribute,
                "missing exposure: `#[api(read)]`, `#[api(write)]` or `#[api(private)]`",
            )
        })?;
        if permission.is_some() && exposure == "Private" {
            return Err(syn::Error::new_spanned(
                attribute,
                "a private method cannot have a permission",
            ));
        }
        Ok(Self {
            exposure,
            description,
            permission,
        })
    }
}
