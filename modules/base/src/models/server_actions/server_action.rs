use crisol_core::typed::{Many2many, Many2one};
use crisol_core::{FieldValues, Value};
use crisol_loader::{ReflectedField, ReflectedModel};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::models::Group;
use crate::services::{ActionResponse, ServerActionRunner};

#[model(
    name = "ir.actions.server",
    description = "Server Actions",
    order = "sequence, name"
)]
pub struct ServerAction {
    pub id: i64,
    #[field(
        string = "Action Name",
        help = "Name shown in the Actions menu",
        required,
        translate
    )]
    pub name: String,
    #[field(
        string = "Sequence",
        help = "When dealing with multiple actions, the execution order is based on the sequence.",
        default = 5
    )]
    pub sequence: i64,
    #[field(
        string = "Model",
        help = "Model on which the server action runs.",
        required,
        index,
        on_delete = "cascade"
    )]
    pub model_id: Many2one<ReflectedModel>,
    #[field(string = "Model Name", related = "model_id.model", store, readonly)]
    pub model_name: Option<String>,
    #[field(
        string = "Type",
        help = "What the action does on each record it runs on.",
        selection = [
            ("object_write", "Update Record"),
            ("object_create", "Create Record"),
            ("object_copy", "Duplicate Record"),
            ("webhook", "Send Webhook Notification"),
            ("multi", "Multi Actions"),
        ],
        default = "object_write",
        required
    )]
    pub state: String,
    #[field(
        string = "Usage",
        selection = [("ir_actions_server", "Server Action"), ("ir_cron", "Scheduled Action")],
        default = "ir_actions_server",
        required
    )]
    pub usage: String,
    #[field(
        string = "Binding Model",
        help = "Setting a value makes this action available in the Actions menu of the model.",
        index,
        on_delete = "cascade"
    )]
    pub binding_model_id: Option<Many2one<ReflectedModel>>,
    #[field(
        string = "Binding Type",
        selection = [("action", "Action"), ("report", "Report")],
        default = "action",
        required
    )]
    pub binding_type: String,
    #[field(
        string = "Binding View Types",
        help = "Views whose Actions menu offers the action: list, form or both.",
        selection = [("list,form", "List and form"), ("form", "Form only"), ("list", "List only")],
        default = "list,form"
    )]
    pub binding_view_types: String,
    #[field(
        string = "Allowed Groups",
        help = "Groups that may run the action; empty: everyone who may read it.",
        relation = "ir_act_server_group_rel",
        column = "act_id",
        comodel_column = "gid"
    )]
    pub group_ids: Many2many<Group>,
    #[field(
        string = "Field to Update",
        help = "Field the action writes.",
        on_delete = "cascade"
    )]
    pub update_field_id: Option<Many2one<ReflectedField>>,
    #[field(
        string = "Value",
        help = "Value written to the field, or name of the record to create.",
        text
    )]
    pub value: Option<String>,
    #[field(
        string = "Record to Create",
        help = "Model of the record the action creates or duplicates.",
        on_delete = "cascade"
    )]
    pub crud_model_id: Option<Many2one<ReflectedModel>>,
    #[field(
        string = "Target Model Name",
        related = "crud_model_id.model",
        store,
        readonly
    )]
    pub crud_model_name: Option<String>,
    #[field(
        string = "Duplicate from",
        help = "Id of the record of the target model the action duplicates.",
        model_field = "crud_model_name"
    )]
    pub resource_id: Option<i64>,
    #[field(
        string = "Link Field",
        help = "Field of the model on which the action runs that receives the created record.",
        on_delete = "cascade"
    )]
    pub link_field_id: Option<Many2one<ReflectedField>>,
    #[field(
        string = "Webhook URL",
        help = "URL that receives a POST request with the record."
    )]
    pub webhook_url: Option<String>,
    #[field(
        string = "Webhook Fields",
        help = "Fields of the record sent with the request; id and model are always sent.",
        relation = "ir_act_server_webhook_field_rel",
        column = "server_id",
        comodel_column = "field_id"
    )]
    pub webhook_field_ids: Many2many<ReflectedField>,
    #[field(
        string = "Child Actions",
        help = "Actions run in sequence by a Multi Actions action.",
        relation = "rel_server_actions",
        column = "server_id",
        comodel_column = "action_id"
    )]
    pub child_ids: Many2many<Self>,
}

#[methods]
impl ServerAction {
    #[api(
        write,
        description = "Show the action in the Actions menu of its model"
    )]
    async fn create_action(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        for row in records.read(environment, &["model_id"]).await? {
            let id = row
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let model = row.get("model_id").cloned().unwrap_or(Value::Null);
            environment
                .browse(Self::NAME, vec![id])
                .write(
                    environment,
                    FieldValues::new().with("binding_model_id", model),
                )
                .await?;
        }
        Ok(ActionResponse::Reload.to_json())
    }

    #[api(write, description = "Remove the action from the Actions menu")]
    async fn unlink_action(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        records
            .write(
                environment,
                FieldValues::new().with("binding_model_id", Value::Null),
            )
            .await?;
        Ok(ActionResponse::Reload.to_json())
    }

    #[api(read, description = "Run the action on the given records")]
    async fn run(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let active_model = arguments
            .get("active_model")
            .and_then(Json::as_str)
            .map(str::to_owned);
        let active_ids: Vec<i64> = arguments
            .get("active_ids")
            .and_then(Json::as_array)
            .map(|ids| ids.iter().filter_map(Json::as_i64).collect())
            .unwrap_or_default();
        let mut answer = json!(false);
        for id in records.ids() {
            answer =
                ServerActionRunner::run(environment, *id, active_model.as_deref(), &active_ids)
                    .await?;
        }
        Ok(answer)
    }
}
