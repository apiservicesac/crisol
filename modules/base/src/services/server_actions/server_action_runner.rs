use crisol_core::{CodeTerm, FieldKind, FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use crisol_security::UserContextLoader;
use serde_json::{Value as Json, json};

use super::ServerActionHandlers;
use crate::BaseModule;
use crate::models::ServerAction;

pub struct ServerActionRunner;

impl ServerActionRunner {
    const MULTI: &'static str = "multi";
    const MAX_DEPTH: usize = 8;
    pub const FORBIDDEN: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "You don't have enough access rights to run this action.",
        file!(),
    );
    pub const WRONG_MODEL: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "This action runs on records of another model.",
        file!(),
    );
    pub const UNKNOWN_TYPE: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "This type of action is not available: install the module that provides it.",
        file!(),
    );
    pub const TOO_DEEP: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "Multi actions are nested too deeply.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 4] = [
        Self::FORBIDDEN,
        Self::WRONG_MODEL,
        Self::UNKNOWN_TYPE,
        Self::TOO_DEEP,
    ];

    pub async fn run(
        environment: &mut Environment,
        action_id: i64,
        active_model: Option<&str>,
        active_ids: &[i64],
    ) -> Result<Json, OrmError> {
        Self::run_nested(environment, action_id, active_model, active_ids, 0).await
    }

    fn run_nested<'a>(
        environment: &'a mut Environment,
        action_id: i64,
        active_model: Option<&'a str>,
        active_ids: &'a [i64],
        depth: usize,
    ) -> crisol_core::BoxFuture<'a, Result<Json, OrmError>> {
        Box::pin(async move {
            if depth > Self::MAX_DEPTH {
                return Err(environment.user_error(Self::TOO_DEEP));
            }
            let action = Self::load(environment, action_id).await?;
            Self::ensure_allowed(environment, &action).await?;
            let model = action
                .get("model_name")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            if active_model.is_some_and(|active| active != model) {
                return Err(environment.user_error(Self::WRONG_MODEL));
            }
            let state = action
                .get("state")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            if state == Self::MULTI {
                let mut answer = json!(false);
                for child in Self::children(environment, &action).await? {
                    let result =
                        Self::run_nested(environment, child, Some(&model), active_ids, depth + 1)
                            .await?;
                    if result != json!(false) {
                        answer = result;
                    }
                }
                return Ok(answer);
            }
            let Some(handler) = ServerActionHandlers::find(environment, &state) else {
                return Err(environment.user_error(Self::UNKNOWN_TYPE));
            };
            Ok(handler
                .run(environment, &action, &model, active_ids)
                .await?
                .unwrap_or(json!(false)))
        })
    }

    async fn load(environment: &mut Environment, action_id: i64) -> Result<FieldValues, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(ServerAction::NAME)?;
        let fields: Vec<&str> = schema
            .fields()
            .iter()
            .filter(|field| !matches!(field.kind, FieldKind::One2many { .. }))
            .map(|field| field.name.as_str())
            .collect();
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(ServerAction::NAME, vec![action_id])
                    .read(environment, &fields)
                    .await
            })
            .await?;
        rows.into_iter().next().ok_or_else(|| {
            crisol_core::CrisolError::Missing(format!("Server action {action_id} does not exist"))
                .into()
        })
    }

    async fn ensure_allowed(
        environment: &mut Environment,
        action: &FieldValues,
    ) -> Result<(), OrmError> {
        let Some(Value::Ids(groups)) = action.get("group_ids") else {
            return Ok(());
        };
        if groups.is_empty() || !environment.enforces_access() {
            return Ok(());
        }
        let user_id = environment.context().user_id().unwrap_or_default();
        let user = UserContextLoader::load(environment, user_id).await?;
        if groups.iter().any(|group| user.group_ids.contains(group)) {
            Ok(())
        } else {
            Err(environment.user_error(Self::FORBIDDEN))
        }
    }

    async fn children(
        environment: &mut Environment,
        action: &FieldValues,
    ) -> Result<Vec<i64>, OrmError> {
        let Some(Value::Ids(children)) = action.get("child_ids") else {
            return Ok(Vec::new());
        };
        let children = children.clone();
        let mut rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(ServerAction::NAME, children)
                    .read(environment, &["sequence"])
                    .await
            })
            .await?;
        rows.sort_by_key(|row| {
            (
                row.get("sequence")
                    .and_then(Value::as_integer)
                    .unwrap_or_default(),
                row.get("id")
                    .and_then(Value::as_integer)
                    .unwrap_or_default(),
            )
        });
        Ok(rows
            .iter()
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect())
    }
}
