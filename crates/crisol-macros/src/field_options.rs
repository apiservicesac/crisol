use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Attribute, Expr, LitInt, LitStr, Path};

use crate::aggregate_expression::AggregateExpression;
use crate::field_default::FieldDefault;
use crate::field_option::FieldOption;
use crate::selection_source::SelectionSource;
use crate::string_list::StringList;

#[derive(Default)]
pub(crate) struct FieldOptions {
    pub span: Option<Span>,
    pub string: Option<LitStr>,
    pub help: Option<LitStr>,
    pub required: bool,
    pub readonly: bool,
    pub writable: Option<Span>,
    pub sensitive: bool,
    pub secret: bool,
    pub tracking: Option<LitInt>,
    pub model_field: Option<LitStr>,
    pub index: Option<TokenStream>,
    pub text: Option<Span>,
    pub selection: Option<(Span, SelectionSource)>,
    pub default: Option<FieldDefault>,
    pub on_delete: Option<(Span, TokenStream)>,
    pub inverse: Option<LitStr>,
    pub inverter: Option<Path>,
    pub searcher: Option<Path>,
    pub relation: Option<LitStr>,
    pub column: Option<LitStr>,
    pub comodel_column: Option<LitStr>,
    pub compute: Option<Path>,
    pub compute_method: Option<LitStr>,
    pub depends: Option<(Span, Vec<LitStr>)>,
    pub aggregate: Option<(Span, AggregateExpression)>,
    pub related: Option<LitStr>,
    pub store: Option<Span>,
    pub translate: Option<Span>,
    pub translate_terms: bool,
    pub max_bytes: Option<LitInt>,
    pub max_width: Option<LitInt>,
    pub max_height: Option<LitInt>,
    pub config_parameter: Option<LitStr>,
    pub implied_group: Option<LitStr>,
    pub group: Option<LitStr>,
    pub default_model: Option<LitStr>,
    pub digits: Option<(Span, TokenStream)>,
    pub currency_field: Option<LitStr>,
}

impl FieldOptions {
    pub(crate) const ATTRIBUTE: &'static str = "field";
    pub(crate) const TERMS_TRANSLATION: &'static str = "terms";
    pub(crate) const DEFAULT_TRACKING: &'static str = "100";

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
                    .and_then(|name| FieldOption::parse(&name.to_string()))
                    .ok_or_else(|| {
                        meta.error(format!(
                            "unknown field option; expected one of: {}",
                            FieldOption::names()
                        ))
                    })?;
                match option {
                    FieldOption::String => options.string = Some(meta.value()?.parse()?),
                    FieldOption::Help => options.help = Some(meta.value()?.parse()?),
                    FieldOption::Required => options.required = true,
                    FieldOption::Readonly => {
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
                    FieldOption::Sensitive => options.sensitive = true,
                    FieldOption::Secret => options.secret = true,
                    FieldOption::ModelField => options.model_field = Some(meta.value()?.parse()?),
                    FieldOption::Tracking => {
                        options.tracking = Some(if meta.input.peek(syn::Token![=]) {
                            meta.value()?.parse()?
                        } else {
                            LitInt::new(Self::DEFAULT_TRACKING, span)
                        });
                    }
                    FieldOption::Text => options.text = Some(span),
                    FieldOption::Index => options.index = Some(Self::parse_index(&meta)?),
                    FieldOption::Selection => {
                        options.selection = Some((span, SelectionSource::parse(&meta)?));
                    }
                    FieldOption::Default => {
                        options.default =
                            Some(FieldDefault::parse(meta.value()?.parse::<Expr>()?)?);
                    }
                    FieldOption::OnDelete => {
                        let policy: LitStr = meta.value()?.parse()?;
                        options.on_delete = Some((span, Self::on_delete_tokens(&policy)?));
                    }
                    FieldOption::Inverse => {
                        let value = meta.value()?;
                        if value.peek(LitStr) {
                            options.inverse = Some(value.parse()?);
                        } else {
                            options.inverter = Some(value.parse()?);
                        }
                    }
                    FieldOption::Search => options.searcher = Some(meta.value()?.parse()?),
                    FieldOption::Relation => options.relation = Some(meta.value()?.parse()?),
                    FieldOption::Column => options.column = Some(meta.value()?.parse()?),
                    FieldOption::ComodelColumn => {
                        options.comodel_column = Some(meta.value()?.parse()?)
                    }
                    FieldOption::Compute => {
                        let value = meta.value()?;
                        if value.peek(LitStr) {
                            options.compute_method = Some(value.parse()?);
                        } else {
                            options.compute = Some(value.parse()?);
                        }
                    }
                    FieldOption::Depends => {
                        options.depends = Some((span, StringList::parse_strings(meta.value()?)?));
                    }
                    FieldOption::Aggregate => {
                        let expression: LitStr = meta.value()?.parse()?;
                        options.aggregate = Some((span, AggregateExpression::parse(&expression)?));
                    }
                    FieldOption::Related => options.related = Some(meta.value()?.parse()?),
                    FieldOption::Store => options.store = Some(span),
                    FieldOption::Translate => {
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
                    FieldOption::MaxBytes => options.max_bytes = Some(meta.value()?.parse()?),
                    FieldOption::MaxWidth => options.max_width = Some(meta.value()?.parse()?),
                    FieldOption::MaxHeight => options.max_height = Some(meta.value()?.parse()?),
                    FieldOption::ConfigParameter => {
                        options.config_parameter = Some(meta.value()?.parse()?);
                    }
                    FieldOption::ImpliedGroup => {
                        options.implied_group = Some(meta.value()?.parse()?)
                    }
                    FieldOption::Group => options.group = Some(meta.value()?.parse()?),
                    FieldOption::DefaultModel => {
                        options.default_model = Some(meta.value()?.parse()?)
                    }
                    FieldOption::Digits => {
                        options.digits = Some((span, Self::parse_digits(&meta)?))
                    }
                    FieldOption::CurrencyField => {
                        options.currency_field = Some(meta.value()?.parse()?)
                    }
                }
                Ok(())
            })?;
        }
        Ok(options)
    }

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
