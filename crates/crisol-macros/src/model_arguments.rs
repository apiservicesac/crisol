use proc_macro2::{Span, TokenStream};
use syn::LitStr;
use syn::parse::Parser;

use crate::model_check::ModelCheck;
use crate::model_delegation::ModelDelegation;

/// The arguments of `#[model(name = "..", description = "..", order = "..",
/// unique = "a, b", inherits = "res.partner:partner_id", parent_store,
/// parent_name = "parent_id", rec_name = "code", owner = "user_id", transient,
/// abstract_model, inherit = "mail.thread", check(..))]`.
/// `unique`, `inherits`, `inherit` and `check` may repeat.
pub(crate) struct ModelArguments {
    pub name: LitStr,
    pub description: LitStr,
    pub order: Option<LitStr>,
    pub unique: Vec<LitStr>,
    pub inherits: Vec<ModelDelegation>,
    pub parent_store: Option<Span>,
    pub parent_name: Option<LitStr>,
    pub rec_name: Option<LitStr>,
    /// The field naming the user who owns a record (the `own` scope).
    pub owner: Option<LitStr>,
    /// Temporary records, like Odoo's `TransientModel`.
    pub transient: Option<Span>,
    /// Records left out of the audit log.
    pub unaudited: Option<Span>,
    /// A mixin without table, like Odoo's `AbstractModel`.
    pub abstract_model: Option<Span>,
    /// Abstract models whose fields and methods the model takes.
    pub inherit: Vec<LitStr>,
    pub checks: Vec<ModelCheck>,
}

impl ModelArguments {
    const KNOWN_OPTIONS: &'static str = "`name`, `description`, `order`, `unique`, `inherits`, \
        `parent_store`, `parent_name`, `rec_name`, `owner`, `transient`, `unaudited`, \
        `abstract_model`, `inherit` or `check`";

    pub(crate) fn parse(arguments: TokenStream) -> syn::Result<Self> {
        let mut name: Option<LitStr> = None;
        let mut description: Option<LitStr> = None;
        let mut order: Option<LitStr> = None;
        let mut unique: Vec<LitStr> = Vec::new();
        let mut inherits: Vec<ModelDelegation> = Vec::new();
        let mut parent_store: Option<Span> = None;
        let mut parent_name: Option<LitStr> = None;
        let mut rec_name: Option<LitStr> = None;
        let mut owner: Option<LitStr> = None;
        let mut transient: Option<Span> = None;
        let mut unaudited: Option<Span> = None;
        let mut abstract_model: Option<Span> = None;
        let mut inherit: Vec<LitStr> = Vec::new();
        let mut checks: Vec<ModelCheck> = Vec::new();
        let parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("name") {
                name = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("description") {
                description = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("order") {
                order = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("unique") {
                unique.push(meta.value()?.parse()?);
            } else if meta.path.is_ident("inherits") {
                inherits.push(ModelDelegation::parse(meta.value()?.parse()?)?);
            } else if meta.path.is_ident("parent_store") {
                parent_store = meta.path.get_ident().map(syn::Ident::span);
            } else if meta.path.is_ident("parent_name") {
                parent_name = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("rec_name") {
                rec_name = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("owner") {
                owner = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("transient") {
                transient = meta.path.get_ident().map(syn::Ident::span);
            } else if meta.path.is_ident("unaudited") {
                unaudited = meta.path.get_ident().map(syn::Ident::span);
            } else if meta.path.is_ident("abstract_model") {
                abstract_model = meta.path.get_ident().map(syn::Ident::span);
            } else if meta.path.is_ident("inherit") {
                inherit.push(meta.value()?.parse()?);
            } else if meta.path.is_ident("check") {
                checks.push(ModelCheck::parse(&meta)?);
            } else {
                return Err(meta.error(format!(
                    "unknown model option; expected {}",
                    Self::KNOWN_OPTIONS
                )));
            }
            Ok(())
        });
        parser.parse2(arguments)?;
        let name = name.ok_or_else(|| {
            syn::Error::new(
                Span::call_site(),
                "missing model name: `#[model(name = \"sale.order\")]`",
            )
        })?;
        if let (Some(parent_name), None) = (&parent_name, parent_store) {
            return Err(syn::Error::new_spanned(
                parent_name,
                "`parent_name` names the parent of `parent_store`: add `parent_store`",
            ));
        }
        let description = description.unwrap_or_else(|| name.clone());
        Ok(Self {
            name,
            description,
            order,
            unique,
            inherits,
            parent_store,
            parent_name,
            rec_name,
            owner,
            transient,
            unaudited,
            abstract_model,
            inherit,
            checks,
        })
    }
}
