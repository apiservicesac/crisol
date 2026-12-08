use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Field, Ident, LitInt, LitStr};

use crate::field_label::FieldLabel;
use crate::field_options::FieldOptions;
use crate::field_type::FieldType;

/// One struct field of a `#[model]` or `#[extend]` struct, checked and ready
/// to become a `FieldDefinition`.
pub(crate) struct ModelField {
    pub ident: Ident,
    field_type: FieldType,
    options: FieldOptions,
}

impl ModelField {
    /// The id column every model has; a struct may declare it to read it.
    pub(crate) const ID: &'static str = "id";

    pub(crate) fn parse(field: &Field) -> syn::Result<Self> {
        let ident = field
            .ident
            .clone()
            .ok_or_else(|| syn::Error::new_spanned(field, "model fields must be named"))?;
        let field_type = FieldType::from_type(&field.ty)?;
        let options = FieldOptions::parse(&field.attrs)?;
        let model_field = Self {
            ident,
            field_type,
            options,
        };
        model_field.validate()?;
        Ok(model_field)
    }

    /// The field name: a raw identifier (`r#type`) names the field `type`.
    pub(crate) fn name(&self) -> String {
        self.ident.unraw().to_string()
    }

    /// `id` is created by the ORM; it is read but never declared.
    pub(crate) fn is_id(&self) -> bool {
        self.ident == Self::ID
    }

    pub(crate) fn definition_tokens(&self) -> syn::Result<TokenStream> {
        let constructor = self.constructor_tokens();
        let string = match &self.options.string {
            Some(label) => label.clone(),
            None => LitStr::new(
                &FieldLabel::from_field_name(&self.name()),
                self.ident.span(),
            ),
        };
        let mut calls = vec![quote!(.string(#string))];
        let options = &self.options;
        if let Some(help) = &options.help {
            calls.push(quote!(.help(#help)));
        }
        if options.required {
            calls.push(quote!(.required()));
        }
        if options.readonly {
            calls.push(quote!(.readonly()));
        }
        if let Some(index) = &options.index {
            calls.push(index.clone());
        }
        if options.sensitive {
            calls.push(quote!(.sensitive()));
        }
        if options.secret {
            calls.push(quote!(.secret()));
        }
        if let Some(model_field) = &options.model_field {
            calls.push(quote!(.model_field(#model_field)));
        }
        if let Some(sequence) = &options.tracking {
            calls.push(quote!(.tracking(#sequence)));
        }
        if let Some(default) = &options.default {
            let takes_text = matches!(self.field_type, FieldType::Char | FieldType::Html);
            calls.push(default.builder_tokens(&self.field_type, takes_text)?);
        }
        if options.translate_terms {
            calls.push(quote!(.translate_terms()));
        } else if options.translate.is_some() {
            calls.push(quote!(.translate()));
        }
        match &options.related {
            Some(source) if self.is_resized_image() => {
                calls.push(quote!(.resized_from(#source)));
            }
            Some(path) => {
                calls.push(quote!(.related(#path)));
                if options.store.is_some() {
                    calls.push(quote!(.store()));
                }
            }
            None => {}
        }
        if let Some(limit) = &options.max_bytes {
            calls.push(quote!(.max_bytes(#limit)));
        }
        if options.max_width.is_some() || options.max_height.is_some() {
            let zero = || LitInt::new("0", self.ident.span());
            let width = options.max_width.clone().unwrap_or_else(zero);
            let height = options.max_height.clone().unwrap_or_else(zero);
            calls.push(quote!(.max_size(#width, #height)));
        }
        if let Some((_, policy)) = &options.on_delete {
            calls.push(quote!(.on_delete(#policy)));
        }
        if let Some((_, depends)) = &options.depends {
            if let Some(computer) = &options.compute {
                calls.push(quote!(.computed(&[#(#depends),*], ::std::sync::Arc::new(#computer))));
            }
            if let Some(method) = &options.compute_method {
                calls.push(quote!(.computed_by_method(&[#(#depends),*], #method)));
            }
            if options.store.is_some() {
                calls.push(quote!(.store()));
            }
            if let Some(searcher) = &options.searcher {
                calls.push(quote!(.search(::std::sync::Arc::new(#searcher))));
            }
            if let Some(inverter) = &options.inverter {
                calls.push(quote!(.inverse(::std::sync::Arc::new(#inverter))));
            }
            if let Some(method) = &options.inverse {
                calls.push(quote!(.inverse_method(#method)));
            }
            if options.writable.is_some() {
                calls.push(quote!(.writable()));
            }
        }
        if let Some((_, aggregate)) = &options.aggregate {
            let aggregate = aggregate.tokens();
            calls.push(quote!(.aggregate(#aggregate)));
        }
        if let Some(key) = &options.config_parameter {
            calls.push(quote!(.config_parameter(#key)));
        }
        if let Some(group) = &options.implied_group {
            calls.push(quote!(.implied_group(#group)));
        }
        if let Some(groups) = &options.group {
            calls.push(quote!(.group(#groups)));
        }
        if let Some(model) = &options.default_model {
            calls.push(quote!(.default_model(#model)));
        }
        if let Some((_, digits)) = &options.digits {
            calls.push(digits.clone());
        }
        if let Some(currency_field) = &options.currency_field {
            calls.push(quote!(.currency_field(#currency_field)));
        }
        Ok(quote!(#constructor #(#calls)*))
    }

    fn constructor_tokens(&self) -> TokenStream {
        let name = self.name();
        let options = &self.options;
        let definition = quote!(::crisol_core::FieldDefinition);
        let comodel = |model: &syn::Type| quote!(<#model as ::crisol_core::typed::ModelName>::NAME);
        match &self.field_type {
            FieldType::Char => match (&options.text, &options.selection, &options.selection_method)
            {
                (Some(_), _, _) => quote!(#definition::text(#name)),
                (None, Some((_, pairs)), _) => {
                    let pairs = pairs.iter().map(|(value, label)| quote!((#value, #label)));
                    quote!(#definition::selection(#name, &[#(#pairs),*]))
                }
                (None, None, Some(method)) => quote!(#definition::selection_from(#name, #method)),
                (None, None, None) => quote!(#definition::char(#name)),
            },
            FieldType::Boolean => quote!(#definition::boolean(#name)),
            FieldType::Integer => quote!(#definition::integer(#name)),
            FieldType::Float => quote!(#definition::float(#name)),
            FieldType::Monetary => quote!(#definition::monetary(#name)),
            FieldType::Date => quote!(#definition::date(#name)),
            FieldType::DateTime => quote!(#definition::datetime(#name)),
            FieldType::Json => quote!(#definition::json(#name)),
            FieldType::Html => quote!(#definition::html(#name)),
            FieldType::Binary => quote!(#definition::binary(#name)),
            FieldType::Image => quote!(#definition::image(#name)),
            FieldType::Properties => quote!(#definition::properties(#name)),
            FieldType::Many2one(model) => {
                let comodel = comodel(model);
                quote!(#definition::many2one(#name, #comodel))
            }
            FieldType::One2many(model) => {
                let comodel = comodel(model);
                let inverse = &options.inverse;
                quote!(#definition::one2many(#name, #comodel, #inverse))
            }
            FieldType::Many2many(model) => {
                let comodel = comodel(model);
                let (relation, column, comodel_column) =
                    (&options.relation, &options.column, &options.comodel_column);
                quote!(#definition::many2many(#name, #comodel, #relation, #column, #comodel_column))
            }
        }
    }

    fn is_textual(&self) -> bool {
        matches!(self.field_type, FieldType::Char)
    }

    /// An `Image` related to another image of the same record (one hop, as
    /// Odoo's `related="image_1920"`): a scaled-down copy of it.
    fn is_resized_image(&self) -> bool {
        matches!(self.field_type, FieldType::Image)
            && self
                .options
                .related
                .as_ref()
                .is_some_and(|path| !path.value().contains('.'))
    }

    fn validate(&self) -> syn::Result<()> {
        let options = &self.options;
        let field_span = options.span.unwrap_or_else(|| self.ident.span());
        let error = |span: Span, message: String| Err(syn::Error::new(span, message));
        let kind = self.field_type.type_name();
        if self.is_id() {
            if !matches!(self.field_type, FieldType::Integer) || options.span.is_some() {
                return error(
                    self.ident.span(),
                    "`id` is created by the ORM: declare it as a plain `id: i64` without `#[field]`"
                        .to_owned(),
                );
            }
            return Ok(());
        }
        if let Some(span) = options.text {
            if !self.is_textual() {
                return error(span, format!("`text` needs a String field, not {kind}"));
            }
            if options.selection.is_some() || options.selection_method.is_some() {
                return error(
                    span,
                    "a field cannot be both `text` and `selection`".to_owned(),
                );
            }
        }
        if let Some((span, _)) = &options.digits
            && !matches!(self.field_type, FieldType::Float | FieldType::Monetary)
        {
            return error(
                *span,
                format!("`digits` needs an f64 or Decimal field, not {kind}"),
            );
        }
        if let Some(currency_field) = &options.currency_field
            && !matches!(self.field_type, FieldType::Monetary)
        {
            return error(
                currency_field.span(),
                format!("`currency_field` needs a Decimal field, not {kind}"),
            );
        }
        if let Some(method) = &options.selection_method
            && !self.is_textual()
        {
            return error(
                method.span(),
                format!("`selection` needs a String field, not {kind}"),
            );
        }
        if let Some((span, pairs)) = &options.selection {
            if !self.is_textual() {
                return error(
                    *span,
                    format!("`selection` needs a String field, not {kind}"),
                );
            }
            if pairs.is_empty() {
                return error(*span, "`selection` needs at least one option".to_owned());
            }
        }
        if let Some((span, _)) = &options.on_delete
            && !matches!(self.field_type, FieldType::Many2one(_))
        {
            return error(
                *span,
                format!("`on_delete` is only for many2one fields, not {kind}"),
            );
        }
        if let Some(group) = options.implied_group.as_ref().or(options.group.as_ref())
            && !matches!(self.field_type, FieldType::Boolean)
            && options.selection.is_none()
            && options.selection_method.is_none()
        {
            return error(
                group.span(),
                format!(
                    "`implied_group` and `group` are for boolean and selection fields, not {kind}"
                ),
            );
        }
        let is_one2many = matches!(self.field_type, FieldType::One2many(_));
        match (&options.inverse, is_one2many) {
            (None, true) => {
                return error(
                    field_span,
                    format!(
                        "one2many field `{}` needs `#[field(inverse = \"..\")]`: the many2one on the comodel that points back",
                        self.ident
                    ),
                );
            }
            (Some(inverse), false) if !options.is_computed() => {
                return error(
                    inverse.span(),
                    format!(
                        "`inverse = \"..\"` names the many2one of a one2many field or the inverse method of a computed field, not of a {kind}"
                    ),
                );
            }
            _ => {}
        }
        self.validate_many2many(field_span)?;
        self.validate_computation()?;
        self.validate_storage_options()
    }

    /// `related`, `store`, `translate`, `max_bytes`, `max_width` and `max_height`.
    fn validate_storage_options(&self) -> syn::Result<()> {
        let options = &self.options;
        let kind = self.field_type.type_name();
        let error = |span: Span, message: String| Err(syn::Error::new(span, message));
        if let (Some(span), None, false) = (options.store, &options.related, options.is_computed())
        {
            return error(
                span,
                "`store` is for related and computed fields: add `related = \"..\"` or `compute = ..`"
                    .to_owned(),
            );
        }
        if let Some(path) = &options.related {
            let hops = path.value();
            let single_hop_allowed = matches!(self.field_type, FieldType::Image);
            if (hops.split('.').count() < 2 && !single_hop_allowed)
                || hops.split('.').any(str::is_empty)
            {
                return error(
                    path.span(),
                    "`related` takes a path like \"partner_id.lang\" (a single field only for a resized Image)".to_owned(),
                );
            }
            let conflicting = [
                options.is_computed().then_some("compute"),
                options.aggregate.as_ref().map(|_| "aggregate"),
                options.default.as_ref().map(|_| "default"),
                options.translate.map(|_| "translate"),
            ];
            if let Some(option) = conflicting.into_iter().flatten().next() {
                return error(
                    path.span(),
                    format!(
                        "a related field takes its value from the path, it cannot have `{option}`"
                    ),
                );
            }
        }
        if let Some(span) = options.translate {
            if !matches!(self.field_type, FieldType::Char | FieldType::Html) {
                return error(
                    span,
                    format!("`translate` needs a String or Html field, not {kind}"),
                );
            }
            if options.selection.is_some()
                || options.selection_method.is_some()
                || options.is_computed()
            {
                return error(
                    span,
                    "selection and computed fields cannot be translated".to_owned(),
                );
            }
        }
        if let Some(limit) = &options.max_bytes {
            if !matches!(self.field_type, FieldType::Image) {
                return error(
                    limit.span(),
                    format!("`max_bytes` is for Image fields, not {kind}"),
                );
            }
            limit.base10_parse::<u64>()?;
        }
        for (option, limit) in [
            ("max_width", &options.max_width),
            ("max_height", &options.max_height),
        ] {
            if let Some(limit) = limit {
                if !matches!(self.field_type, FieldType::Image) {
                    return error(
                        limit.span(),
                        format!("`{option}` is for Image fields, not {kind}"),
                    );
                }
                limit.base10_parse::<u32>()?;
            }
        }
        Ok(())
    }

    /// The many2one target model's struct name, for `parent_store` checks.
    pub(crate) fn many2one_target(&self) -> Option<String> {
        self.field_type.many2one_target()
    }

    fn validate_many2many(&self, field_span: Span) -> syn::Result<()> {
        let options = &self.options;
        let table_options = [&options.relation, &options.column, &options.comodel_column];
        if matches!(self.field_type, FieldType::Many2many(_)) {
            if table_options.iter().any(|option| option.is_none()) {
                return Err(syn::Error::new(
                    field_span,
                    format!(
                        "many2many field `{}` needs `relation = \"..\", column = \"..\", comodel_column = \"..\"`",
                        self.ident
                    ),
                ));
            }
        } else if let Some(option) = table_options.iter().find_map(|option| option.as_ref()) {
            return Err(syn::Error::new(
                option.span(),
                "`relation`, `column` and `comodel_column` are only for many2many fields",
            ));
        }
        Ok(())
    }

    fn validate_computation(&self) -> syn::Result<()> {
        let options = &self.options;
        if let (Some(_), Some(method)) = (&options.compute, &options.compute_method) {
            return Err(syn::Error::new_spanned(
                method,
                "`compute` takes either a type or a method name, not both",
            ));
        }
        let compute_span = options
            .compute
            .as_ref()
            .map(syn::spanned::Spanned::span)
            .or_else(|| options.compute_method.as_ref().map(LitStr::span));
        match (compute_span, &options.depends) {
            (Some(span), None) => {
                return Err(syn::Error::new(
                    span,
                    "`compute` needs `depends = [\"field\", ..]`",
                ));
            }
            (None, Some((span, _))) => {
                return Err(syn::Error::new(
                    *span,
                    "`depends` needs `compute = Computer`",
                ));
            }
            (Some(_), Some((span, depends))) if depends.is_empty() => {
                return Err(syn::Error::new(*span, "`depends` needs at least one field"));
            }
            _ => {}
        }
        if let (Some(inverter), false) = (&options.inverter, options.is_computed()) {
            return Err(syn::Error::new_spanned(
                inverter,
                "`inverse = Type` is for computed fields: add `compute = ..`",
            ));
        }
        if let Some(searcher) = &options.searcher
            && (!options.is_computed() || options.store.is_some())
        {
            return Err(syn::Error::new_spanned(
                searcher,
                "`search = Type` is for computed fields without `store`",
            ));
        }
        if let Some(span) = options.writable
            && (!options.is_computed() || options.store.is_none())
        {
            return Err(syn::Error::new(
                span,
                "`readonly = false` is for stored computed fields: add `compute = ..` and `store`",
            ));
        }
        if let (Some((span, _)), true) = (&options.aggregate, options.is_computed()) {
            return Err(syn::Error::new(
                *span,
                "a field is either `compute` or `aggregate`, not both",
            ));
        }
        Ok(())
    }
}
