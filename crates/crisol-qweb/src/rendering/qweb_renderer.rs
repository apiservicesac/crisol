use crisol_core::BoxFuture;

use crate::{
    AttributeInstruction, CallDirective, CompiledTemplate, DynamicValue, ExpressionEvaluator,
    FormatPart, FormatString, HtmlEscaper, OptionsDirective, OutputDirective, QwebContext,
    QwebError, QwebScope, QwebValue, TemplateElement, TemplateNode, ValueDisplay, ValueIterator,
};

/// Renders compiled templates to HTML. Every value is escaped unless it is
/// Markup; `t-call` copies the caller's variables, renders its content
/// first (its `t-set` become variables of the called template, as reports
/// set `address` for `web.external_layout`) and gives it as `0`.
pub struct QwebRenderer;

impl QwebRenderer {
    /// Deepest chain of `t-call`, against templates calling themselves.
    pub const MAX_DEPTH: usize = 64;
    /// The variable holding the content of a `t-call`.
    pub(crate) const CALL_CONTENT: &'static str = "0";

    pub async fn render(
        template: &CompiledTemplate,
        scope: QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<String, QwebError> {
        let mut scope = scope;
        let mut output = String::new();
        Self::nodes(
            &template.nodes,
            &template.name,
            &mut scope,
            context,
            &mut output,
            0,
        )
        .await?;
        Ok(output)
    }

    /// Renders the template of an external identifier, found through the context.
    pub async fn render_named(
        name: &str,
        scope: QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<String, QwebError> {
        let template = context.template(name).await?;
        Self::render(&template, scope, context).await
    }

    fn nodes<'a>(
        nodes: &'a [TemplateNode],
        template: &'a str,
        scope: &'a mut QwebScope,
        context: &'a mut dyn QwebContext,
        output: &'a mut String,
        depth: usize,
    ) -> BoxFuture<'a, Result<(), QwebError>> {
        Box::pin(async move {
            for node in nodes {
                match node {
                    TemplateNode::Static(html) => output.push_str(html),
                    TemplateNode::Element(element) => {
                        Self::element(element, template, scope, context, output, depth).await?;
                    }
                    TemplateNode::Conditional(branches) => {
                        for branch in branches {
                            let chosen = match &branch.condition {
                                None => true,
                                Some(condition) => {
                                    ExpressionEvaluator::evaluate(condition, scope, &mut *context)
                                        .await
                                        .map_err(|error| {
                                            error.located(template, &branch.element.location)
                                        })?
                                        .is_truthy()
                                }
                            };
                            if chosen {
                                Self::element(
                                    &branch.element,
                                    template,
                                    scope,
                                    context,
                                    output,
                                    depth,
                                )
                                .await?;
                                break;
                            }
                        }
                    }
                }
            }
            Ok(())
        })
    }

    async fn element(
        element: &TemplateElement,
        template: &str,
        scope: &mut QwebScope,
        context: &mut dyn QwebContext,
        output: &mut String,
        depth: usize,
    ) -> Result<(), QwebError> {
        Self::grouped_element(element, template, scope, context, output, depth)
            .await
            .map_err(|error| error.located(template, &element.location))
    }

    async fn grouped_element(
        element: &TemplateElement,
        template: &str,
        scope: &mut QwebScope,
        context: &mut dyn QwebContext,
        output: &mut String,
        depth: usize,
    ) -> Result<(), QwebError> {
        if let Some(groups) = &element.groups
            && !context.has_groups(groups).await?
        {
            return Ok(());
        }
        let Some(directive) = &element.foreach else {
            return Self::element_body(element, template, scope, context, output, depth).await;
        };
        let iterable =
            ExpressionEvaluator::evaluate(&directive.iterable, scope, &mut *context).await?;
        let (items, values): (Vec<QwebValue>, Vec<QwebValue>) = match &iterable {
            QwebValue::Integer(count) => {
                let items: Vec<QwebValue> = (0..*count).map(QwebValue::Integer).collect();
                (items.clone(), items)
            }
            QwebValue::Dict(entries) => entries.iter().cloned().unzip(),
            other => {
                let items = ValueIterator::items(other)?;
                (items.clone(), items)
            }
        };
        let size = items.len();
        let variable = &directive.variable;
        let mut loop_scope = scope.clone();
        for (index, (item, value)) in items.into_iter().zip(values).enumerate() {
            loop_scope.set(variable, item);
            loop_scope.set(&format!("{variable}_value"), value);
            loop_scope.set(
                &format!("{variable}_index"),
                QwebValue::Integer(index as i64),
            );
            loop_scope.set(&format!("{variable}_size"), QwebValue::Integer(size as i64));
            loop_scope.set(&format!("{variable}_first"), QwebValue::Boolean(index == 0));
            loop_scope.set(
                &format!("{variable}_last"),
                QwebValue::Boolean(index + 1 == size),
            );
            loop_scope.set(
                &format!("{variable}_odd"),
                QwebValue::Boolean(index % 2 == 1),
            );
            loop_scope.set(
                &format!("{variable}_even"),
                QwebValue::Boolean(index % 2 == 0),
            );
            loop_scope.set(
                &format!("{variable}_parity"),
                QwebValue::from(if index % 2 == 0 { "even" } else { "odd" }),
            );
            Self::element_body(element, template, &mut loop_scope, context, output, depth).await?;
        }
        Ok(())
    }

    async fn element_body(
        element: &TemplateElement,
        template: &str,
        scope: &mut QwebScope,
        context: &mut dyn QwebContext,
        output: &mut String,
        depth: usize,
    ) -> Result<(), QwebError> {
        if let Some(condition) = &element.condition
            && !ExpressionEvaluator::evaluate(condition, scope, &mut *context)
                .await?
                .is_truthy()
        {
            return Ok(());
        }
        if let Some(log) = &element.log {
            let value = ExpressionEvaluator::evaluate(log, scope, &mut *context).await?;
            tracing::info!(template, value = %ValueDisplay::repr(&value), "t-log");
        }
        if let Some(call) = &element.call {
            return Self::call(element, call, template, scope, context, output, depth).await;
        }
        if let Some(set) = &element.set {
            let value = match &set.value {
                Some(value) => Self::dynamic_value(value, scope, context).await?,
                None => {
                    let mut body = String::new();
                    let mut body_scope = scope.clone();
                    Self::nodes(
                        &element.children,
                        template,
                        &mut body_scope,
                        context,
                        &mut body,
                        depth,
                    )
                    .await?;
                    QwebValue::markup(body)
                }
            };
            scope.set(&set.variable, value);
            return Ok(());
        }
        let content = match &element.output {
            None => None,
            Some(output_directive) => {
                let options = Self::options(&element.options, scope, context).await?;
                Self::output(output_directive, &options, scope, context).await?
            }
        };
        if let Some(tag) = &element.tag {
            output.push('<');
            output.push_str(tag);
            for (name, value) in Self::attributes(&element.attributes, scope, context).await? {
                output.push(' ');
                output.push_str(&name);
                output.push_str("=\"");
                output.push_str(&value);
                output.push('"');
            }
            if content.is_none() && element.children.is_empty() && TemplateElement::is_void(tag) {
                output.push_str("/>");
                return Ok(());
            }
            output.push('>');
        }
        match content {
            Some(html) => output.push_str(&html),
            None => {
                Self::nodes(&element.children, template, scope, context, output, depth).await?;
            }
        }
        if let Some(tag) = &element.tag {
            output.push_str("</");
            output.push_str(tag);
            output.push('>');
        }
        Ok(())
    }

    /// The HTML of `t-out` or `t-field`; `None` when the value is `None` or
    /// `False` (or the field is empty), so the element's content shows instead.
    async fn output(
        directive: &OutputDirective,
        options: &QwebValue,
        scope: &QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<Option<String>, QwebError> {
        match directive {
            OutputDirective::Out(expression) => {
                let value = ExpressionEvaluator::evaluate(expression, scope, &mut *context).await?;
                if value.is_none_or_false() {
                    return Ok(None);
                }
                match options.get("widget") {
                    Some(_) => context.widget(&value, options).await,
                    None => Ok(Some(ValueDisplay::html(&value))),
                }
            }
            OutputDirective::Field { record, field_name } => {
                match ExpressionEvaluator::evaluate(record, scope, &mut *context).await? {
                    QwebValue::Records(records) if records.len() == 1 => {
                        context.field(&records, field_name, options).await
                    }
                    QwebValue::Records(records) if records.is_empty() => Ok(None),
                    other => Err(QwebError::evaluation(format!(
                        "t-field needs a single record, not {}",
                        ValueDisplay::text(&other)
                    ))),
                }
            }
        }
    }

    async fn call(
        element: &TemplateElement,
        call: &CallDirective,
        template: &str,
        scope: &mut QwebScope,
        context: &mut dyn QwebContext,
        output: &mut String,
        depth: usize,
    ) -> Result<(), QwebError> {
        if depth >= Self::MAX_DEPTH {
            return Err(QwebError::evaluation(
                "t-call is nested too deep: does a template call itself?",
            ));
        }
        let name = Self::format(&call.template, scope, context).await?;
        let mut body = String::new();
        let mut call_scope = scope.clone();
        if !element.children.is_empty() {
            Self::nodes(
                &element.children,
                template,
                &mut call_scope,
                context,
                &mut body,
                depth,
            )
            .await?;
        }
        for (variable, value) in &call.arguments {
            let value = Self::dynamic_value(value, scope, context).await?;
            call_scope.set(variable, value);
        }
        if let Some(spread) = &call.spread {
            match ExpressionEvaluator::evaluate(spread, scope, &mut *context).await? {
                QwebValue::Dict(entries) => {
                    for (key, value) in entries.iter() {
                        call_scope.set(&ValueDisplay::text(key), value.clone());
                    }
                }
                other if other.is_none_or_false() => {}
                other => {
                    return Err(QwebError::evaluation(format!(
                        "t-args must be a dict, not {}",
                        other.type_name()
                    )));
                }
            }
        }
        call_scope.set(Self::CALL_CONTENT, QwebValue::markup(body));
        let language = match &call.language {
            Some(language) => {
                let value = ExpressionEvaluator::evaluate(language, scope, &mut *context).await?;
                value
                    .as_text()
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned)
            }
            None => None,
        };
        let previous = language.as_ref().map(|language| {
            let previous = context.language();
            context.set_language(language);
            previous
        });
        let result = async {
            let called = context.template(&name).await?;
            Self::nodes(
                &called.nodes,
                &called.name,
                &mut call_scope,
                context,
                output,
                depth + 1,
            )
            .await
        }
        .await;
        if let Some(previous) = previous {
            context.set_language(&previous);
        }
        result
    }

    async fn attributes(
        instructions: &[AttributeInstruction],
        scope: &QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<Vec<(String, String)>, QwebError> {
        let mut attributes: Vec<(String, Option<String>)> = Vec::new();
        let mut put = |name: String, value: Option<String>| match attributes
            .iter_mut()
            .find(|(existing, _)| *existing == name)
        {
            Some(attribute) => attribute.1 = value,
            None => attributes.push((name, value)),
        };
        for instruction in instructions {
            match instruction {
                AttributeInstruction::Static { name, value } => {
                    put(name.clone(), Some(HtmlEscaper::escape(value)));
                }
                AttributeInstruction::Dynamic { name, value } => {
                    let value = Self::dynamic_value(value, scope, context).await?;
                    put(name.clone(), Self::attribute_value(&value));
                }
                AttributeInstruction::Spread(expression) => {
                    let value =
                        ExpressionEvaluator::evaluate(expression, scope, &mut *context).await?;
                    match value {
                        QwebValue::Dict(entries) => {
                            for (key, value) in entries.iter() {
                                put(ValueDisplay::text(key), Self::attribute_value(value));
                            }
                        }
                        QwebValue::List(pair) if pair.len() == 2 => {
                            put(
                                ValueDisplay::text(&pair[0]),
                                Self::attribute_value(&pair[1]),
                            );
                        }
                        other if other.is_none_or_false() => {}
                        other => {
                            return Err(QwebError::evaluation(format!(
                                "t-att must be a dict or a pair, not {}",
                                other.type_name()
                            )));
                        }
                    }
                }
            }
        }
        Ok(attributes
            .into_iter()
            .filter_map(|(name, value)| value.map(|value| (name, value)))
            .collect())
    }

    /// An attribute's escaped value; `None` and `False` leave it out.
    fn attribute_value(value: &QwebValue) -> Option<String> {
        match value {
            value if value.is_none_or_false() => None,
            QwebValue::Markup(html) => Some(html.to_string()),
            other => Some(HtmlEscaper::escape(&ValueDisplay::text(other))),
        }
    }

    async fn dynamic_value(
        value: &DynamicValue,
        scope: &QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        match value {
            DynamicValue::Expression(expression) => {
                ExpressionEvaluator::evaluate(expression, scope, context).await
            }
            DynamicValue::Format(format) => {
                Ok(QwebValue::from(Self::format(format, scope, context).await?))
            }
        }
    }

    /// A format string's text; `None` and `False` insert nothing.
    pub async fn format(
        format: &FormatString,
        scope: &QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<String, QwebError> {
        let mut text = String::new();
        for part in &format.parts {
            match part {
                FormatPart::Literal(literal) => text.push_str(literal),
                FormatPart::Expression(expression) => {
                    let value =
                        ExpressionEvaluator::evaluate(expression, scope, &mut *context).await?;
                    if !value.is_none_or_false() {
                        text.push_str(&ValueDisplay::text(&value));
                    }
                }
            }
        }
        Ok(text)
    }

    /// `t-options` merged with its `t-options-key` entries, as a dict.
    async fn options(
        options: &OptionsDirective,
        scope: &QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        if options.is_empty() {
            return Ok(QwebValue::dict(Vec::new()));
        }
        let mut entries: Vec<(QwebValue, QwebValue)> = match &options.base {
            Some(base) => match ExpressionEvaluator::evaluate(base, scope, &mut *context).await? {
                QwebValue::Dict(entries) => entries.iter().cloned().collect(),
                other => {
                    return Err(QwebError::evaluation(format!(
                        "t-options must be a dict, not {}",
                        other.type_name()
                    )));
                }
            },
            None => Vec::new(),
        };
        for (key, expression) in &options.entries {
            let value = ExpressionEvaluator::evaluate(expression, scope, &mut *context).await?;
            match entries
                .iter_mut()
                .find(|(existing, _)| existing.as_text() == Some(key.as_str()))
            {
                Some(entry) => entry.1 = value,
                None => entries.push((QwebValue::from(key.as_str()), value)),
            }
        }
        Ok(QwebValue::dict(entries))
    }
}
