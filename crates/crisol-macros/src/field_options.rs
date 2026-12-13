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
    pub copy: Option<bool>,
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
    pub config_parameter: Option<syn::Expr>,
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
                options.apply(option, &meta, span)?;
                Ok(())
            })?;
        }
        Ok(options)
    }

    fn apply(
        &mut self,
        option: FieldOption,
        meta: &syn::meta::ParseNestedMeta,
        span: Span,
    ) -> syn::Result<()> {
        match option {
            FieldOption::String => self.string = Some(meta.value()?.parse()?),
            FieldOption::Help => self.help = Some(meta.value()?.parse()?),
            FieldOption::Required => self.required = true,
            FieldOption::Readonly => self.apply_readonly(meta, span)?,
            FieldOption::Sensitive => self.sensitive = true,
            FieldOption::Secret => self.secret = true,
            FieldOption::ModelField => self.model_field = Some(meta.value()?.parse()?),
            FieldOption::Tracking => {
                self.tracking = Some(if meta.input.peek(syn::Token![=]) {
                    meta.value()?.parse()?
                } else {
                    LitInt::new(Self::DEFAULT_TRACKING, span)
                });
            }
            FieldOption::Text => self.text = Some(span),
            FieldOption::Index => self.index = Some(Self::parse_index(meta)?),
            FieldOption::Selection => {
                self.selection = Some((span, SelectionSource::parse(meta)?));
            }
            FieldOption::Default => {
                self.default = Some(FieldDefault::parse(meta.value()?.parse::<Expr>()?)?);
            }
            FieldOption::OnDelete => {
                let policy: LitStr = meta.value()?.parse()?;
                self.on_delete = Some((span, Self::on_delete_tokens(&policy)?));
            }
            FieldOption::Inverse => {
                let value = meta.value()?;
                if value.peek(LitStr) {
                    self.inverse = Some(value.parse()?);
                } else {
                    self.inverter = Some(value.parse()?);
                }
            }
            FieldOption::Search => self.searcher = Some(meta.value()?.parse()?),
            FieldOption::Relation => self.relation = Some(meta.value()?.parse()?),
            FieldOption::Column => self.column = Some(meta.value()?.parse()?),
            FieldOption::ComodelColumn => self.comodel_column = Some(meta.value()?.parse()?),
            FieldOption::Compute => {
                let value = meta.value()?;
                if value.peek(LitStr) {
                    self.compute_method = Some(value.parse()?);
                } else {
                    self.compute = Some(value.parse()?);
                }
            }
            FieldOption::Depends => {
                self.depends = Some((span, StringList::parse_strings(meta.value()?)?));
            }
            FieldOption::Aggregate => {
                let expression: LitStr = meta.value()?.parse()?;
                self.aggregate = Some((span, AggregateExpression::parse(&expression)?));
            }
            FieldOption::Related => self.related = Some(meta.value()?.parse()?),
            FieldOption::Store => self.store = Some(span),
            FieldOption::Translate => self.apply_translate(meta, span)?,
            FieldOption::MaxBytes => self.max_bytes = Some(meta.value()?.parse()?),
            FieldOption::MaxWidth => self.max_width = Some(meta.value()?.parse()?),
            FieldOption::MaxHeight => self.max_height = Some(meta.value()?.parse()?),
            FieldOption::ConfigParameter => {
                self.config_parameter = Some(meta.value()?.parse()?);
            }
            FieldOption::ImpliedGroup => self.implied_group = Some(meta.value()?.parse()?),
            FieldOption::Group => self.group = Some(meta.value()?.parse()?),
            FieldOption::DefaultModel => self.default_model = Some(meta.value()?.parse()?),
            FieldOption::Digits => self.digits = Some((span, Self::parse_digits(meta)?)),
            FieldOption::CurrencyField => self.currency_field = Some(meta.value()?.parse()?),
            FieldOption::Copy => {
                let flag: syn::LitBool = meta.value()?.parse()?;
                self.copy = Some(flag.value);
            }
        }
        Ok(())
    }

    fn apply_readonly(&mut self, meta: &syn::meta::ParseNestedMeta, span: Span) -> syn::Result<()> {
        if !meta.input.peek(syn::Token![=]) {
            self.readonly = true;
            return Ok(());
        }
        let flag: syn::LitBool = meta.value()?.parse()?;
        self.readonly = flag.value;
        if !flag.value {
            self.writable = Some(span);
        }
        Ok(())
    }

    fn apply_translate(
        &mut self,
        meta: &syn::meta::ParseNestedMeta,
        span: Span,
    ) -> syn::Result<()> {
        self.translate = Some(span);
        if meta.input.peek(syn::Token![=]) {
            let mode: LitStr = meta.value()?.parse()?;
            if mode.value() != Self::TERMS_TRANSLATION {
                return Err(syn::Error::new(
                    mode.span(),
                    "`translate` takes no value or `\"terms\"`",
                ));
            }
            self.translate_terms = true;
        }
        Ok(())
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
