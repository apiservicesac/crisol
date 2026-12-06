use crisol_core::typed::{Many2one, One2many};
use crisol_core::{CrisolError, Domain, DomainOperator, FieldValues, Value};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, Operation, OrmError, RecordSet, SearchOptions};
use crisol_security::{AccessExplanation, PermissionEngine, PermissionExplainer};
use serde_json::{Value as JsonValue, json};

use super::{
    AccessExplanationField, AccessExplanationLine, Grant, ReflectedField, ReflectedModel, User,
};

/// `crisol.access.explain`: Explain Access, the wizard that answers why a
/// user may or may not do an operation on a model or one of its records,
/// standard or named by a method (`#[api(permission = ..)]`):
/// the decision, its reason and how each permission of the model weighs,
/// the deciding ones first, with the fields restricted to the user. The
/// wizard belongs to who opened it (`create_uid`), not to the user explained.
#[model(
    name = "crisol.access.explain",
    description = "Explain Access",
    owner = "create_uid",
    transient
)]
pub struct AccessExplanationWizard {
    pub id: i64,
    #[field(string = "User", help = "The user whose access is explained", required)]
    pub user_id: Many2one<User>,
    #[field(string = "Model", help = "The model of the operation", required)]
    pub model_id: Many2one<ReflectedModel>,
    #[field(
        string = "Operation",
        help = "What the user would do",
        selection = [
            ("read", "Read"),
            ("create", "Create"),
            ("write", "Write"),
            ("unlink", "Delete"),
            ("archive", "Archive"),
            ("export", "Export"),
            ("import", "Import"),
            ("print", "Print")
        ],
        required,
        default = "read"
    )]
    pub operation: String,
    #[field(
        string = "Named Operation",
        help = "A permission a method of the model declares (`#[api(permission = ..)]`); it replaces the operation",
        selection = "permission_get"
    )]
    pub permission: Option<String>,
    #[field(
        string = "Record ID",
        help = "A record of the model; empty explains the operation on the model"
    )]
    pub record_id: Option<i64>,
    #[field(
        string = "Decision",
        help = "Whether the user may do it",
        selection = [("allowed", "Allowed"), ("denied", "Denied")]
    )]
    pub decision: Option<String>,
    #[field(
        string = "Reason",
        help = "Why the user may or may not do it",
        selection = [
            ("granted", "A permission of the user gives the operation"),
            ("no_grant", "No permission of the user gives the operation"),
            ("prohibited", "A prohibition refuses the operation"),
            ("outside_scope", "The record is outside the records the permissions cover"),
            ("company", "The record belongs to a company of which the user is not a member")
        ]
    )]
    pub reason: Option<String>,
    #[field(
        string = "Permissions",
        help = "The permissions of the model, the deciding ones first",
        inverse = "explain_id"
    )]
    pub line_ids: One2many<AccessExplanationLine>,
    #[field(
        string = "Restricted Fields",
        help = "Fields of the model hidden from or read-only for the user",
        inverse = "explain_id"
    )]
    pub field_ids: One2many<AccessExplanationField>,
}

#[methods]
impl AccessExplanationWizard {
    /// The named operations of every model as selection options
    #[api(private)]
    async fn permission_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = (records, arguments);
        Ok(JsonValue::Array(
            Self::named_permissions(environment)
                .into_iter()
                .map(|name| json!([name, name]))
                .collect(),
        ))
    }

    /// Explain: fills the decision, its reason and the lines, and shows the
    /// wizard again
    #[api(write)]
    async fn action_explain(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = arguments;
        environment
            .ensure_operation(Grant::NAME, Operation::READ, &[])
            .await?;
        let wizard = records
            .read(
                environment,
                &[
                    "user_id",
                    "model_id",
                    "operation",
                    "permission",
                    "record_id",
                ],
            )
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| OrmError::Core(CrisolError::Validation("no wizard".to_owned())))?;
        let wizard_id = records.ids()[0];
        let user_id = Self::integer(&wizard, "user_id");
        let model = Self::model_name(environment, Self::integer(&wizard, "model_id")).await?;
        let operation = match wizard.get("permission").and_then(Value::as_text) {
            Some(permission) => Operation::from_permission(&model, permission)
                .ok_or_else(|| {
                    OrmError::Core(CrisolError::Validation(format!(
                        "`{permission}` is not an operation of {model}"
                    )))
                })?
                .to_owned(),
            None => wizard
                .get("operation")
                .and_then(Value::as_text)
                .unwrap_or(Operation::READ)
                .to_owned(),
        };
        let record_id = Some(Self::integer(&wizard, "record_id")).filter(|id| *id > 0);
        let explanation = PermissionExplainer::explain(
            environment,
            &PermissionEngine::new(),
            user_id,
            &model,
            &operation,
            record_id,
        )
        .await?;
        Self::store(environment, wizard_id, &model, &explanation).await?;
        Ok(json!({
            "type": "ir.actions.act_window",
            "res_model": Self::NAME,
            "res_id": wizard_id,
            "target": "new",
            "views": [[false, "form"]],
        }))
    }
}

impl AccessExplanationWizard {
    /// The named operations methods declare (`res.users.apikeys.generate`),
    /// by name.
    fn named_permissions(environment: &Environment) -> Vec<String> {
        let registry = environment.registry();
        let mut names: Vec<String> = registry
            .models()
            .flat_map(|schema| registry.methods_of(&schema.name))
            .filter_map(|chain| chain.permission.clone())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// Replaces the result of the wizard with an explanation.
    async fn store(
        environment: &mut Environment,
        wizard_id: i64,
        model: &str,
        explanation: &AccessExplanation,
    ) -> Result<(), OrmError> {
        let of_wizard = Domain::condition("explain_id", DomainOperator::Equal, json!(wizard_id));
        for line_model in [AccessExplanationLine::NAME, AccessExplanationField::NAME] {
            environment
                .search(line_model, &of_wizard, &SearchOptions::new())
                .await?
                .unlink(environment)
                .await?;
        }
        let mut grants: Vec<_> = explanation.grants.iter().collect();
        grants.sort_by_key(|grant| !explanation.deciding_grant_ids.contains(&grant.id));
        let lines: Vec<FieldValues> = grants
            .into_iter()
            .enumerate()
            .map(|(position, grant)| {
                let matches = match grant.matches {
                    Some(true) => Value::from("yes"),
                    Some(false) => Value::from("no"),
                    None => Value::Null,
                };
                FieldValues::new()
                    .with("explain_id", wizard_id)
                    .with("sequence", i64::try_from(position).unwrap_or(i64::MAX))
                    .with(
                        "decides",
                        explanation.deciding_grant_ids.contains(&grant.id),
                    )
                    .with("grant_id", grant.id)
                    .with("effect", grant.effect.as_str())
                    .with("applies", grant.applies)
                    .with("covers", grant.covers)
                    .with("matches", matches)
            })
            .collect();
        if !lines.is_empty() {
            environment
                .create(AccessExplanationLine::NAME, lines)
                .await?;
        }
        let fields = Self::field_lines(environment, wizard_id, model, &explanation.fields).await?;
        if !fields.is_empty() {
            environment
                .create(AccessExplanationField::NAME, fields)
                .await?;
        }
        environment
            .browse(Self::NAME, vec![wizard_id])
            .write(
                environment,
                FieldValues::new()
                    .with("decision", explanation.decision.as_str())
                    .with("reason", explanation.reason.as_str()),
            )
            .await
    }

    /// One line per restricted field, pointing at its `ir.model.fields`.
    async fn field_lines(
        environment: &mut Environment,
        wizard_id: i64,
        model: &str,
        restricted: &[(String, String)],
    ) -> Result<Vec<FieldValues>, OrmError> {
        if restricted.is_empty() {
            return Ok(Vec::new());
        }
        let names: Vec<&str> = restricted.iter().map(|(field, _)| field.as_str()).collect();
        let reflected = environment
            .search_read(
                ReflectedField::NAME,
                &Domain::condition("model", DomainOperator::Equal, json!(model))
                    .and(Domain::condition("name", DomainOperator::In, json!(names))),
                &["name"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(restricted
            .iter()
            .filter_map(|(field, level)| {
                let field_id = reflected
                    .iter()
                    .find(|row| row.get("name").and_then(Value::as_text) == Some(field.as_str()))
                    .and_then(|row| row.get("id").and_then(Value::as_integer))?;
                Some(
                    FieldValues::new()
                        .with("explain_id", wizard_id)
                        .with("field_id", field_id)
                        .with("level", level.as_str()),
                )
            })
            .collect())
    }

    /// The technical name of an `ir.model`.
    async fn model_name(environment: &mut Environment, model_id: i64) -> Result<String, OrmError> {
        Ok(environment
            .browse(ReflectedModel::NAME, vec![model_id])
            .read(environment, &["model"])
            .await?
            .first()
            .and_then(|row| row.get("model").and_then(Value::as_text))
            .unwrap_or_default()
            .to_owned())
    }

    fn integer(values: &FieldValues, field_name: &str) -> i64 {
        values
            .get(field_name)
            .and_then(Value::as_integer)
            .unwrap_or_default()
    }
}
