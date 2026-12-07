use crisol_core::CrisolError;
use crisol_orm::{Environment, OrmError};
use crisol_qweb::{
    ExpressionEvaluator, ExpressionParser, InlineTemplate, QwebError, QwebRecords, QwebRenderer,
    QwebScope, QwebValue, TemplateCompiler, ValueMethods,
};

use crate::services::{HtmlFragment, RecordQwebContext};

/// Renders QWeb templates and inline templates over the database, with the
/// variables Odoo gives every template: `user`, `res_company`, `lang` and
/// the `time` module.
pub struct QwebRendering;

impl QwebRendering {
    pub const USER_MODEL: &'static str = "res.users";
    pub const COMPANY_MODEL: &'static str = "res.company";

    /// The template of an external identifier; the fields of `prefetch`'s
    /// records are read together.
    pub async fn render(
        environment: &mut Environment,
        template: &str,
        scope: QwebScope,
        prefetch: &[QwebRecords],
    ) -> Result<String, OrmError> {
        let scope = Self::with_globals(environment, scope);
        let mut context = RecordQwebContext::new(environment);
        for records in prefetch {
            context.remember(records);
        }
        let result = QwebRenderer::render_named(template, scope, &mut context).await;
        Self::finish(result, &mut context)
    }

    /// An HTML fragment written in QWeb (an email template's body), compiled
    /// each time: it is no view.
    pub async fn render_fragment(
        environment: &mut Environment,
        name: &str,
        html: &str,
        scope: QwebScope,
    ) -> Result<String, OrmError> {
        let template =
            TemplateCompiler::compile(name, &HtmlFragment::parse(html)).map_err(Self::invalid)?;
        let scope = Self::with_globals(environment, scope);
        let mut context = RecordQwebContext::new(environment);
        let result = QwebRenderer::render(&template, scope, &mut context).await;
        Self::finish(result, &mut context)
    }

    /// An inline template (`Hello {{ object.name }}`) as plain text.
    pub async fn render_inline(
        environment: &mut Environment,
        text: &str,
        scope: QwebScope,
    ) -> Result<String, OrmError> {
        let template = InlineTemplate::parse(text).map_err(Self::invalid)?;
        let scope = Self::with_globals(environment, scope);
        let mut context = RecordQwebContext::new(environment);
        let result = template.render(&scope, &mut context).await;
        Self::finish(result, &mut context)
    }

    /// The value of a Python expression (`print_report_name`, `attachment`).
    pub async fn evaluate(
        environment: &mut Environment,
        expression: &str,
        scope: QwebScope,
    ) -> Result<QwebValue, OrmError> {
        let expression = ExpressionParser::parse(expression).map_err(Self::invalid)?;
        let scope = Self::with_globals(environment, scope);
        let mut context = RecordQwebContext::new(environment);
        let result = ExpressionEvaluator::evaluate(&expression, &scope, &mut context).await;
        Self::finish(result, &mut context)
    }

    /// The scope with Odoo's global variables, unless it has them already.
    pub fn with_globals(environment: &Environment, scope: QwebScope) -> QwebScope {
        let mut scope = scope;
        let globals = [
            (
                "user",
                QwebValue::Records(QwebRecords::new(
                    Self::USER_MODEL,
                    environment.user_id().into_iter().collect(),
                )),
            ),
            (
                "res_company",
                QwebValue::Records(QwebRecords::new(
                    Self::COMPANY_MODEL,
                    environment.company_id().into_iter().collect(),
                )),
            ),
            ("lang", QwebValue::from(environment.language())),
            ("time", QwebValue::Module(ValueMethods::TIME_MODULE.into())),
        ];
        for (name, value) in globals {
            if scope.get(name).is_none() {
                scope.set(name, value);
            }
        }
        scope
    }

    /// The rendering's result; when the ORM stopped it, the ORM's error
    /// (an access error stays one).
    fn finish<T>(
        result: Result<T, QwebError>,
        context: &mut RecordQwebContext<'_>,
    ) -> Result<T, OrmError> {
        result.map_err(|error| {
            context
                .take_failure()
                .unwrap_or_else(|| Self::invalid(error))
        })
    }

    fn invalid(error: QwebError) -> OrmError {
        CrisolError::Validation(error.to_string()).into()
    }
}
