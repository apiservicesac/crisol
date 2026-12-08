use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Attribute, Expr, LitInt, LitStr, Path};

use crate::aggregate_expression::AggregateExpression;
use crate::field_default::FieldDefault;
use crate::string_list::StringList;

/// Everything written in the `#[field(...)]` attributes of one struct field.
#[derive(Default)]
pub(crate) struct FieldOptions {
    /// Span of the first `#[field]` attribute, for errors about the whole field.
    pub span: Option<Span>,
    pub string: Option<LitStr>,
    pub help: Option<LitStr>,
    pub required: bool,
    pub readonly: bool,
    /// `readonly = false`: a stored computed field the user may write.
    pub writable: Option<Span>,
    pub sensitive: bool,
    pub secret: bool,
    /// `tracking` or `tracking = 2`: changes logged in the chatter.
    pub tracking: Option<LitInt>,
    /// `model_field = "res_model"`: the integer is a record of that model.
    pub model_field: Option<LitStr>,
    pub index: Option<TokenStream>,
    pub text: Option<Span>,
    pub selection: Option<(Span, Vec<(LitStr, LitStr)>)>,
    /// `selection = "method"`: options answered by a model method.
    pub selection_method: Option<LitStr>,
    pub default: Option<FieldDefault>,
    pub on_delete: Option<(Span, TokenStream)>,
    /// `inverse = "field"` of a one2many: the many2one pointing back.
    pub inverse: Option<LitStr>,
    /// `inverse = Type` of a computed field: what writing it does.
    pub inverter: Option<Path>,
    /// `search = Type` of a computed field without `store`.
    pub searcher: Option<Path>,
    pub relation: Option<LitStr>,
    pub column: Option<LitStr>,
    pub comodel_column: Option<LitStr>,
    pub compute: Option<Path>,
    /// `compute = "method"`: computed by a model method, which may read
    /// other records through the environment.
    pub compute_method: Option<LitStr>,
    pub depends: Option<(Span, Vec<LitStr>)>,
    pub aggregate: Option<(Span, AggregateExpression)>,
    pub related: Option<LitStr>,
    pub store: Option<Span>,
    pub translate: Option<Span>,
    /// `translate = "terms"`: translated term by term (XML values).
    pub translate_terms: bool,
    pub max_bytes: Option<LitInt>,
    pub max_width: Option<LitInt>,
    pub max_height: Option<LitInt>,
    pub config_parameter: Option<LitStr>,
    pub implied_group: Option<LitStr>,
    pub group: Option<LitStr>,
    pub default_model: Option<LitStr>,
    /// `digits = "Product Price"` or `digits = (16, 4)`: the decimals of a
    /// float or monetary field, as builder tokens.
    pub digits: Option<(Span, TokenStream)>,
    /// `currency_field = "currency_id"` of a monetary field.
    pub currency_field: Option<LitStr>,
}

impl FieldOptions {
    pub(crate) const ATTRIBUTE: &'static str = "field";
    pub(crate) const TERMS_TRANSLATION: &'static str = "terms";
    /// The order of `tracking` without a number (Odoo's `tracking=True`).
    pub(crate) const DEFAULT_TRACKING: &'static str = "100";

    const KNOWN_OPTIONS: &'static str = "string, help, required, readonly, index, sensitive, secret, tracking, model_field, \
        text, selection, default, on_delete, inverse, search, relation, column, comodel_column, \
        compute, depends, aggregate, related, store, translate, max_bytes, max_width, max_height, \
        config_parameter, implied_group, group, default_model, digits, currency_field";

    /// Whether `compute` names a type or a method.
    pub(crate) fn is_computed(&self) -> bool {
        self.compute.is_some() || self.compute_method.is_some()
    }

    pub(crate) fn parse(attributes: &[Attribute]) -> syn::Result<Self> {
        let mut options = Self::default();
        for attribute in attributes
            .iter()
            .filter(|attribute| attribute.path().is_ident(Self::ATTRIBUTE))
        {
            options
                .span
                .get_or_insert_with(|| attribute.pound_token.span);
            attribute.parse_nested_meta(|meta| {
                let span = meta
                    .path
                    .segments
                    .first()
                    .map_or_else(Span::call_site, |segment| segment.ident.span());
                let option = meta
                    .path
                    .get_ident()
                    .map(ToString::to_string)
                    .unwrap_or_default();
                match option.as_str() {
                    "string" => options.string = Some(meta.value()?.parse()?),
                    "help" => options.help = Some(meta.value()?.parse()?),
                    "required" => options.required = true,
                    "readonly" => {
                        if meta.input.peek(syn::Token![=]) {
                            let flag: syn::LitBool = meta.value()?.parse()?;
                            options.readonly = flag.value;
                            if !flag.value {
                                options.writable = Some(span);
                            }
                        } else {
                            options.readonly = true;
                        }
                    }
                    "sensitive" => options.sensitive = true,
                    "secret" => options.secret = true,
                    "model_field" => options.model_field = Some(meta.value()?.parse()?),
                    "tracking" => {
                        options.tracking = Some(if meta.input.peek(syn::Token![=]) {
                            meta.value()?.parse()?
                        } else {
                            LitInt::new(Self::DEFAULT_TRACKING, span)
                        });
                    }
                    "text" => options.text = Some(span),
                    "index" => options.index = Some(Self::parse_index(&meta)?),
                    "selection" => {
                        let value = meta.value()?;
                        if value.peek(LitStr) {
                            options.selection_method = Some(value.parse()?);
                        } else {
                            options.selection = Some((span, StringList::parse_pairs(value)?));
                        }
                    }
                    "default" => {
                        options.default =
                            Some(FieldDefault::parse(meta.value()?.parse::<Expr>()?)?);
                    }
                    "on_delete" => {
                        let policy: LitStr = meta.value()?.parse()?;
                        options.on_delete = Some((span, Self::on_delete_tokens(&policy)?));
                    }
                    "inverse" => {
                        let value = meta.value()?;
                        if value.peek(LitStr) {
                            options.inverse = Some(value.parse()?);
                        } else {
                            options.inverter = Some(value.parse()?);
                        }
                    }
                    "search" => options.searcher = Some(meta.value()?.parse()?),
                    "relation" => options.relation = Some(meta.value()?.parse()?),
                    "column" => options.column = Some(meta.value()?.parse()?),
                    "comodel_column" => options.comodel_column = Some(meta.value()?.parse()?),
                    "compute" => {
                        let value = meta.value()?;
                        if value.peek(LitStr) {
                            options.compute_method = Some(value.parse()?);
                        } else {
                            options.compute = Some(value.parse()?);
                        }
                    }
                    "depends" => {
                        options.depends = Some((span, StringList::parse_strings(meta.value()?)?));
                    }
                    "aggregate" => {
                        let expression: LitStr = meta.value()?.parse()?;
                        options.aggregate = Some((span, AggregateExpression::parse(&expression)?));
                    }
                    "related" => options.related = Some(meta.value()?.parse()?),
                    "store" => options.store = Some(span),
                    "translate" => {
                        options.translate = Some(span);
                        if meta.input.peek(syn::Token![=]) {
                            let mode: LitStr = meta.value()?.parse()?;
                            if mode.value() != Self::TERMS_TRANSLATION {
                                return Err(syn::Error::new(
                                    mode.span(),
                                    "`translate` takes no value or `\"terms\"`",
                                ));
                            }
                            options.translate_terms = true;
                        }
                    }
                    "max_bytes" => options.max_bytes = Some(meta.value()?.parse()?),
                    "max_width" => options.max_width = Some(meta.value()?.parse()?),
                    "max_height" => options.max_height = Some(meta.value()?.parse()?),
                    "config_parameter" => {
                        options.config_parameter = Some(meta.value()?.parse()?);
                    }
                    "implied_group" => options.implied_group = Some(meta.value()?.parse()?),
                    "group" => options.group = Some(meta.value()?.parse()?),
                    "default_model" => options.default_model = Some(meta.value()?.parse()?),
                    "digits" => options.digits = Some((span, Self::parse_digits(&meta)?)),
                    "currency_field" => options.currency_field = Some(meta.value()?.parse()?),
                    _ => {
                        return Err(meta.error(format!(
                            "unknown field option; expected one of: {}",
                            Self::KNOWN_OPTIONS
                        )));
                    }
                }
                Ok(())
            })?;
        }
        Ok(options)
    }

    /// `"Product Price"` names a decimal precision, `(16, 4)` fixes one.
    fn parse_digits(meta: &syn::meta::ParseNestedMeta) -> syn::Result<TokenStream> {
        let value: Expr = meta.value()?.parse()?;
        match &value {
            Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(name),
                ..
            }) => Ok(quote!(.decimal_precision(#name))),
            Expr::Tuple(tuple) if tuple.elems.len() == 2 => {
                let precision = &tuple.elems[0];
                let scale = &tuple.elems[1];
                Ok(quote!(.digits(#precision, #scale)))
            }
            _ => Err(syn::Error::new_spanned(
                value,
                "`digits` takes a precision name (\"Product Price\") or `(precision, scale)`",
            )),
        }
    }

    fn parse_index(meta: &syn::meta::ParseNestedMeta) -> syn::Result<TokenStream> {
        if !meta.input.peek(syn::Token![=]) {
            return Ok(quote!(.index(true)));
        }
        let kind: LitStr = meta.value()?.parse()?;
        match kind.value().as_str() {
            "btree" => Ok(quote!(.index(true))),
            "trigram" => Ok(quote!(.trigram_index())),
            "btree_trigram" => Ok(quote!(.btree_and_trigram_index())),
            "none" => Ok(quote!(.index(false))),
            _ => Err(syn::Error::new_spanned(
                kind,
                "unknown index; expected \"btree\", \"trigram\", \"btree_trigram\" or \"none\"",
            )),
        }
    }

    fn on_delete_tokens(policy: &LitStr) -> syn::Result<TokenStream> {
        match policy.value().as_str() {
            "cascade" => Ok(quote!(::crisol_core::OnDelete::Cascade)),
            "restrict" => Ok(quote!(::crisol_core::OnDelete::Restrict)),
            "set_null" => Ok(quote!(::crisol_core::OnDelete::SetNull)),
            _ => Err(syn::Error::new_spanned(
                policy,
                "unknown on_delete policy; expected \"cascade\", \"restrict\" or \"set_null\"",
            )),
        }
    }
}
