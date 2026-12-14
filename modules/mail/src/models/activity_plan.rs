use crisol_core::typed::{Many2one, One2many};
use crisol_core::{Domain, Order, Value};
use crisol_loader::ReflectedModel;
use crisol_macros::{methods, model};
use crisol_module_base::models::Company;
use crisol_orm::{Environment, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as Json, json};

use super::{ActivityMixin, ActivityPlanTemplate};

#[model(
    name = "mail.activity.plan",
    description = "Activity Plan",
    order = "id desc"
)]
pub struct ActivityPlan {
    pub id: i64,
    #[field(string = "Name", required, translate)]
    pub name: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(string = "Company", default = company(), on_delete = "cascade")]
    pub company_id: Option<Many2one<Company>>,
    #[field(
        string = "Applies to",
        help = "Specify a model if the plan should only be available for it; leave empty for every document",
        selection = "activity_models",
        index
    )]
    pub res_model: Option<String>,
    #[field(string = "Activities", inverse = "plan_id")]
    pub template_ids: One2many<ActivityPlanTemplate>,
}

#[methods]
impl ActivityPlan {
    /// The models whose records take activities, by their label in the user's language.
    #[api(private)]
    async fn activity_models(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        let registry = environment.registry().clone();
        let models: Vec<&str> = registry
            .models()
            .filter(|schema| {
                schema.inherits_from(ActivityMixin::NAME)
                    && !schema.is_transient()
                    && !schema.is_abstract()
            })
            .map(|schema| schema.name())
            .collect();
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        ReflectedModel::NAME,
                        &Domain::is_in("model", json!(models)),
                        &["model", "name"],
                        &SearchOptions::new().order(Order::by("name")),
                    )
                    .await
            })
            .await?;
        Ok(Json::Array(
            rows.iter()
                .map(|row| {
                    json!([
                        row.get("model").and_then(Value::as_text),
                        row.get("name").and_then(Value::as_text)
                    ])
                })
                .collect(),
        ))
    }
}
