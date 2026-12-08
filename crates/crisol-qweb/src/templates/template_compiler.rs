use crisol_expression::{Expression, ExpressionParser};
use crisol_views::{XmlElement, XmlNode};

use crate::{
    AttributeInstruction, CallDirective, CompiledTemplate, ConditionalBranch, DynamicValue,
    FormatString, HtmlEscaper, LoopDirective, OutputDirective, QwebError, QwebRenderer,
    SetDirective, TemplateElement, TemplateNode,
};

/// Compiles the arch of a QWeb view (`<t t-name>`, its extensions already
/// applied) into nodes, once: elements without directives become HTML,
/// expressions are parsed, `t-if`/`t-elif`/`t-else` chains are grouped.
/// The directives of Odoo 20 are supported, except the ones reports and
/// emails do not need (`t-call-assets`, `t-cache`, `t-debug`); `t-esc` and
/// `t-raw`, removed in Odoo 20, are refused.
pub struct TemplateCompiler {
    template: String,
}

impl TemplateCompiler {
    const NAME_ATTRIBUTE: &'static str = "t-name";
    const IGNORED: [&'static str; 2] = ["t-name", "t-translation"];
    const REMOVED: [&'static str; 2] = ["t-esc", "t-raw"];
    const CALL_FORMAT_SUFFIX: &'static str = ".f";
    const TRANSLATE_SUFFIX: &'static str = ".translate";

    pub fn compile(name: &str, arch: &XmlElement) -> Result<CompiledTemplate, QwebError> {
        let compiler = Self {
            template: name.to_owned(),
        };
        let mut root = arch.clone();
        root.remove_attribute(Self::NAME_ATTRIBUTE);
        Ok(CompiledTemplate {
            name: name.to_owned(),
            nodes: compiler.nodes(&[XmlNode::Element(root)])?,
        })
    }

    fn nodes(&self, children: &[XmlNode]) -> Result<Vec<TemplateNode>, QwebError> {
        let mut nodes = Vec::new();
        let mut index = 0;
        while index < children.len() {
            match &children[index] {
                XmlNode::Text(text) => nodes.push(TemplateNode::Static(HtmlEscaper::escape(text))),
                XmlNode::Element(element) => {
                    if element.attribute("t-elif").is_some()
                        || element.attribute("t-else").is_some()
                    {
                        return Err(self.error(&format!(
                            "{}: t-elif and t-else must follow a t-if",
                            Self::describe(element)
                        )));
                    }
                    if element.attribute("t-if").is_some()
                        && element.attribute("t-foreach").is_none()
                    {
                        let (chain, next) = self.chain(children, index)?;
                        nodes.push(chain);
                        index = next;
                        continue;
                    }
                    nodes.push(self.node(element)?);
                }
            }
            index += 1;
        }
        Ok(Self::merge_static(nodes))
    }

    /// The `t-if` at `start` and the `t-elif`/`t-else` siblings after it
    /// (whitespace between them is dropped); answers where the chain ends.
    fn chain(
        &self,
        children: &[XmlNode],
        start: usize,
    ) -> Result<(TemplateNode, usize), QwebError> {
        let mut branches = Vec::new();
        let mut position = start;
        let mut directive = "t-if";
        while let XmlNode::Element(element) = &children[position] {
            let condition = match directive {
                "t-else" => None,
                _ => Some(self.expression(element, directive)?),
            };
            branches.push(ConditionalBranch {
                condition,
                element: self.element(element)?,
            });
            if directive == "t-else" {
                position += 1;
                break;
            }
            let mut next = position + 1;
            while children.get(next).is_some_and(XmlNode::is_blank_text) {
                next += 1;
            }
            let following = children.get(next).and_then(XmlNode::as_element);
            directive = match following {
                Some(sibling) if sibling.attribute("t-elif").is_some() => "t-elif",
                Some(sibling) if sibling.attribute("t-else").is_some() => "t-else",
                _ => {
                    position += 1;
                    break;
                }
            };
            position = next;
        }
        Ok((TemplateNode::Conditional(branches), position))
    }

    fn node(&self, element: &XmlElement) -> Result<TemplateNode, QwebError> {
        if Self::is_static(element) {
            let mut html = String::new();
            Self::write_static(element, &mut html);
            return Ok(TemplateNode::Static(html));
        }
        Ok(TemplateNode::Element(Box::new(self.element(element)?)))
    }

    fn element(&self, element: &XmlElement) -> Result<TemplateElement, QwebError> {
        let is_t = element.name == "t";
        let mut compiled = TemplateElement {
            tag: (!is_t).then(|| element.name.clone()),
            location: Self::describe(element),
            ..TemplateElement::default()
        };
        let is_call = element.attribute("t-call").is_some();
        for attribute in &element.attributes {
            let name = attribute.name.as_str();
            let value = attribute.value.as_str();
            match name {
                "t-if" if element.attribute("t-foreach").is_some() => {
                    compiled.condition = Some(self.parse(element, value)?);
                }
                "t-if" | "t-elif" | "t-else" | "t-as" | "t-value" | "t-valuef" | "t-lang"
                | "t-args" => {}
                "t-foreach" => {
                    compiled.foreach = Some(LoopDirective {
                        iterable: self.parse(element, value)?,
                        variable: element
                            .attribute("t-as")
                            .ok_or_else(|| self.located_error(element, "t-foreach needs t-as"))?
                            .to_owned(),
                    });
                }
                "t-set" => {
                    if !is_t {
                        return Err(self.located_error(element, "t-set must be on a <t> element"));
                    }
                    compiled.set = Some(SetDirective {
                        variable: value.to_owned(),
                        value: self.set_value(element)?,
                    });
                }
                "t-out" => compiled.output = Some(OutputDirective::Out(self.out(element, value)?)),
                "t-field" => {
                    if is_t {
                        return Err(
                            self.located_error(element, "t-field cannot be on a <t> element")
                        );
                    }
                    compiled.output = Some(self.field(element, value)?);
                }
                "t-call" => {
                    if !is_t {
                        return Err(self.located_error(element, "t-call must be on a <t> element"));
                    }
                    compiled.call = Some(self.call(element, value)?);
                }
                "t-options" => compiled.options.base = Some(self.parse(element, value)?),
                "t-att" => compiled
                    .attributes
                    .push(AttributeInstruction::Spread(self.parse(element, value)?)),
                "t-groups" | "groups" => compiled.groups = Some(value.to_owned()),
                "t-log" => compiled.log = Some(self.parse(element, value)?),
                _ if Self::IGNORED.contains(&name) => {}
                _ if Self::REMOVED.contains(&name) => {
                    return Err(self.located_error(
                        element,
                        &format!("{name} was removed in Odoo 20: use t-out"),
                    ));
                }
                _ => {
                    if let Some(key) = name.strip_prefix("t-options-") {
                        compiled
                            .options
                            .entries
                            .push((key.to_owned(), self.parse(element, value)?));
                    } else if let Some(attribute_name) = name.strip_prefix("t-att-") {
                        compiled.attributes.push(AttributeInstruction::Dynamic {
                            name: attribute_name.to_owned(),
                            value: DynamicValue::Expression(self.parse(element, value)?),
                        });
                    } else if let Some(attribute_name) = name.strip_prefix("t-attf-") {
                        compiled.attributes.push(AttributeInstruction::Dynamic {
                            name: attribute_name
                                .trim_end_matches(Self::TRANSLATE_SUFFIX)
                                .to_owned(),
                            value: DynamicValue::Format(self.format(element, value)?),
                        });
                    } else if name.starts_with("t-") {
                        return Err(self.located_error(
                            element,
                            &format!("the directive {name} is not supported"),
                        ));
                    } else if !is_call {
                        compiled.attributes.push(AttributeInstruction::Static {
                            name: name.to_owned(),
                            value: value.to_owned(),
                        });
                    }
                }
            }
        }
        if let Some(call) = compiled.call.as_mut()
            && let Some(position) = compiled
                .options
                .entries
                .iter()
                .position(|(key, _)| key == "lang")
        {
            call.language
                .get_or_insert(compiled.options.entries.remove(position).1);
        }
        compiled.children = self.nodes(&element.children)?;
        Ok(compiled)
    }

    fn set_value(&self, element: &XmlElement) -> Result<Option<DynamicValue>, QwebError> {
        if let Some(value) = element.attribute("t-value") {
            return Ok(Some(DynamicValue::Expression(self.parse(element, value)?)));
        }
        if let Some(value) = element.attribute("t-valuef") {
            return Ok(Some(DynamicValue::Format(self.format(element, value)?)));
        }
        Ok(None)
    }

    /// `t-out="0"` writes the content given to a `t-call`, not the number.
    fn out(&self, element: &XmlElement, source: &str) -> Result<Expression, QwebError> {
        match source.trim() == QwebRenderer::CALL_CONTENT {
            true => Ok(Expression::Name(QwebRenderer::CALL_CONTENT.to_owned())),
            false => self.parse(element, source),
        }
    }

    /// `t-field="record.field_name"`.
    fn field(&self, element: &XmlElement, source: &str) -> Result<OutputDirective, QwebError> {
        match self.parse(element, source)? {
            Expression::Attribute { object, name } => Ok(OutputDirective::Field {
                record: *object,
                field_name: name,
            }),
            _ => Err(self.located_error(element, "t-field must be `record.field_name`")),
        }
    }

    fn call(&self, element: &XmlElement, source: &str) -> Result<CallDirective, QwebError> {
        let mut arguments = Vec::new();
        for attribute in &element.attributes {
            let name = attribute.name.as_str();
            if name.starts_with("t-") {
                continue;
            }
            let argument = match name.strip_suffix(Self::CALL_FORMAT_SUFFIX) {
                Some(variable) => (
                    variable.to_owned(),
                    DynamicValue::Format(self.format(element, &attribute.value)?),
                ),
                None => (
                    name.to_owned(),
                    DynamicValue::Expression(self.parse(element, &attribute.value)?),
                ),
            };
            arguments.push(argument);
        }
        Ok(CallDirective {
            template: self.format(element, source)?,
            arguments,
            spread: element
                .attribute("t-args")
                .map(|value| self.parse(element, value))
                .transpose()?,
            language: element
                .attribute("t-lang")
                .map(|value| self.parse(element, value))
                .transpose()?,
        })
    }

    fn expression(&self, element: &XmlElement, directive: &str) -> Result<Expression, QwebError> {
        let source = element.attribute(directive).unwrap_or_default();
        self.parse(element, source)
    }

    fn parse(&self, element: &XmlElement, source: &str) -> Result<Expression, QwebError> {
        ExpressionParser::parse(source)
            .map_err(|error| self.located_error(element, &error.to_string()))
    }

    fn format(&self, element: &XmlElement, source: &str) -> Result<FormatString, QwebError> {
        FormatString::parse(source).map_err(|error| self.located_error(element, &error.to_string()))
    }

    /// No directive on the element nor below it.
    fn is_static(element: &XmlElement) -> bool {
        element
            .attributes
            .iter()
            .all(|attribute| !attribute.name.starts_with("t-") && attribute.name != "groups")
            && element.child_elements().all(Self::is_static)
    }

    fn write_static(element: &XmlElement, html: &mut String) {
        let is_t = element.name == "t";
        if !is_t {
            html.push('<');
            html.push_str(&element.name);
            for attribute in &element.attributes {
                html.push(' ');
                html.push_str(&attribute.name);
                html.push_str("=\"");
                html.push_str(&HtmlEscaper::escape(&attribute.value));
                html.push('"');
            }
            if element.children.is_empty() && TemplateElement::is_void(&element.name) {
                html.push_str("/>");
                return;
            }
            html.push('>');
        }
        for child in &element.children {
            match child {
                XmlNode::Text(text) => html.push_str(&HtmlEscaper::escape(text)),
                XmlNode::Element(child) => Self::write_static(child, html),
            }
        }
        if !is_t {
            html.push_str("</");
            html.push_str(&element.name);
            html.push('>');
        }
    }

    fn merge_static(nodes: Vec<TemplateNode>) -> Vec<TemplateNode> {
        let mut merged: Vec<TemplateNode> = Vec::with_capacity(nodes.len());
        for node in nodes {
            match (merged.last_mut(), node) {
                (Some(TemplateNode::Static(previous)), TemplateNode::Static(next)) => {
                    previous.push_str(&next)
                }
                (_, node) => merged.push(node),
            }
        }
        merged
    }

    /// `<span t-field="doc.name">`: the element with its directives.
    fn describe(element: &XmlElement) -> String {
        let directives: Vec<String> = element
            .attributes
            .iter()
            .filter(|attribute| attribute.name.starts_with("t-"))
            .map(|attribute| format!("{}=\"{}\"", attribute.name, attribute.value))
            .collect();
        match directives.is_empty() {
            true => format!("<{}>", element.name),
            false => format!("<{} {}>", element.name, directives.join(" ")),
        }
    }

    fn located_error(&self, element: &XmlElement, reason: &str) -> QwebError {
        self.error(&format!("{}: {reason}", Self::describe(element)))
    }

    fn error(&self, reason: &str) -> QwebError {
        QwebError::Template {
            template: self.template.clone(),
            reason: reason.to_owned(),
        }
    }
}
