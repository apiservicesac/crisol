use crisol_core::CrisolError;
use crisol_expression::ExpressionParser;
use crisol_orm::{Environment, OrmError};
use crisol_qweb::{
    ExpressionEvaluator, InlineTemplate, QwebError, QwebRecords, QwebRenderer, QwebScope,
    QwebValue, TemplateCompiler, ValueMethods,
};

use crate::models::{Company, User};
use crate::services::{HtmlFragment, RecordQwebContext};

pub struct QwebRendering;

impl QwebRendering {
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

    pub async fn evaluate(
        environment: &mut Environment,
        expression: &str,
        scope: QwebScope,
    ) -> Result<QwebValue, OrmError> {
        let expression =
            ExpressionParser::parse(expression).map_err(|error| Self::invalid(error.into()))?;
        let scope = Self::with_globals(environment, scope);
        let mut context = RecordQwebContext::new(environment);
        let result = ExpressionEvaluator::evaluate(&expression, &scope, &mut context).await;
        Self::finish(result, &mut context)
    }

    pub fn with_globals(environment: &Environment, scope: QwebScope) -> QwebScope {
        let mut scope = scope;
        let globals = [
            (
                "user",
                QwebValue::Records(QwebRecords::new(
                    User::NAME,
                    environment.context().user_id().into_iter().collect(),
                )),
            ),
            (
                "res_company",
                QwebValue::Records(QwebRecords::new(
                    Company::NAME,
                    environment.context().company_id().into_iter().collect(),
                )),
            ),
            ("lang", QwebValue::from(environment.context().language())),
            ("time", QwebValue::Module(ValueMethods::TIME_MODULE.into())),
        ];
        for (name, value) in globals {
            if scope.get(name).is_none() {
                scope.set(name, value);
            }
        }
        scope
    }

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
