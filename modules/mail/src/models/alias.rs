use crisol_core::typed::Many2one;
use crisol_loader::ReflectedModel;
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::AliasDomain;

#[model(
    name = "mail.alias",
    description = "Email Aliases",
    order = "alias_model_id, alias_name",
    rec_name = "alias_name",
    unique = "alias_name, alias_domain_id"
)]
pub struct Alias {
    pub id: i64,
    #[field(
        string = "Alias Name",
        help = "The name of the email alias, e.g. 'jobs' if you want to catch emails for <jobs@example.com>",
        index
    )]
    pub alias_name: Option<String>,
    #[field(string = "Alias Domain", index, on_delete = "restrict")]
    pub alias_domain_id: Option<Many2one<AliasDomain>>,
    #[field(
        string = "Alias Email",
        compute = "compute_alias_full_name",
        store,
        depends = ["alias_name", "alias_domain_id"]
    )]
    pub alias_full_name: Option<String>,
    #[field(
        string = "Aliased Model",
        help = "The model (Crisol Document Kind) to which this alias corresponds. Any incoming email that does not reply to an existing record will cause the creation of a new record of this model (e.g. a Project Task)",
        required,
        on_delete = "cascade"
    )]
    pub alias_model_id: Many2one<ReflectedModel>,
    #[field(
        string = "Default Values",
        help = "A JSON object of default values used when creating new records for this alias.",
        text,
        default = "{}",
        required
    )]
    pub alias_defaults: String,
    #[field(
        string = "Record Thread ID",
        help = "Optional ID of a thread (record) to which all incoming messages will be attached, even if they did not reply to it. If set, this will disable the creation of new records completely."
    )]
    pub alias_force_thread_id: Option<i64>,
    #[field(
        string = "Alias Contact Security",
        selection = [
            ("everyone", "Everyone"),
            ("partners", "Authenticated Partners"),
            ("followers", "Followers only")
        ],
        default = "everyone",
        required,
        help = "Policy to post a message on the document using the mailgateway.\n- everyone: everyone can post\n- partners: only authenticated partners\n- followers: only followers of the related document or members of following channels\n"
    )]
    pub alias_contact: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
}

#[methods]
impl Alias {
    #[api(private)]
    async fn compute_alias_full_name(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let rows = ComputeArguments::records(&arguments);
        let domain_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("alias_domain_id").and_then(Json::as_i64))
            .collect();
        let domains = environment
            .display_names(AliasDomain::NAME, &domain_ids)
            .await?;
        Ok(Json::Array(
            rows.iter()
                .map(|row| {
                    let name = row.get("alias_name").and_then(Json::as_str);
                    let domain = row
                        .get("alias_domain_id")
                        .and_then(Json::as_i64)
                        .and_then(|id| domains.get(&id));
                    match (name, domain) {
                        (Some(name), Some(domain)) => Json::String(format!("{name}@{domain}")),
                        (Some(name), None) => Json::String(name.to_owned()),
                        _ => Json::Bool(false),
                    }
                })
                .collect(),
        ))
    }
}
