use crisol_core::typed::Many2many;
use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as JsonValue, json};

use super::InstalledModule;
use crate::services::ModuleChanges;

/// `base.module.uninstall`: the confirmation Odoo shows before uninstalling
/// a module, listing the installed applications that go with it, or every
/// module with Show All (on by default when no application is chosen).
#[model(
    name = "base.module.uninstall",
    description = "Module Uninstall",
    transient
)]
pub struct ModuleUninstall {
    pub id: i64,
    #[field(
        string = "Modules",
        help = "Modules to uninstall",
        relation = "base_module_uninstall_ir_module_module_rel",
        column = "base_module_uninstall_id",
        comodel_column = "ir_module_module_id"
    )]
    pub module_ids: Many2many<InstalledModule>,
    #[field(
        string = "Show All",
        help = "List the technical modules that go too, not only the applications",
        default = false
    )]
    pub show_all: bool,
    #[field(
        string = "Impacted modules",
        help = "The modules to uninstall and the installed modules that depend on them",
        relation = "base_module_uninstall_impacted_rel",
        column = "base_module_uninstall_id",
        comodel_column = "ir_module_module_id",
        compute = "compute_impacted_module_ids",
        depends = ["module_ids", "show_all"]
    )]
    pub impacted_module_ids: Many2many<InstalledModule>,
}

#[methods]
impl ModuleUninstall {
    /// Uninstall: marks the modules and the ones depending on them; the
    /// server removes them once the request commits
    #[api(write)]
    async fn action_uninstall(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = arguments;
        let mut names = Vec::new();
        for record in records.read(environment, &["module_ids"]).await? {
            let Some(Value::Ids(ids)) = record.get("module_ids") else {
                continue;
            };
            names.extend(InstalledModule::names(environment, ids).await?);
        }
        ModuleChanges::mark(environment, &[], &names).await?;
        Ok(json!({ "type": "ir.actions.client", "tag": InstalledModule::RELOAD }))
    }

    /// The modules uninstalling takes along, applications first; without
    /// Show All, only the applications (Odoo's `_compute_impacted_module_ids`)
    #[api(private)]
    async fn compute_impacted_module_ids(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = records;
        let mut answer = Vec::new();
        for record in ComputeArguments::records(&arguments) {
            let module_ids: Vec<i64> = record["module_ids"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(JsonValue::as_i64)
                .collect();
            let show_all = record["show_all"].as_bool().unwrap_or(false);
            answer.push(json!(
                Self::impacted(environment, &module_ids, show_all).await?
            ));
        }
        Ok(JsonValue::Array(answer))
    }
}

impl ModuleUninstall {
    /// The wizard for some modules, with the installed modules uninstalling
    /// them takes along.
    pub async fn open(
        environment: &mut Environment,
        module_ids: &[i64],
    ) -> Result<JsonValue, OrmError> {
        let applications = environment
            .browse(InstalledModule::NAME, module_ids.to_vec())
            .read(environment, &["application"])
            .await?;
        let any_application = applications
            .iter()
            .any(|module| module.get("application") == Some(&Value::Boolean(true)));
        let wizard = environment
            .create(
                Self::NAME,
                vec![
                    FieldValues::new()
                        .with("module_ids", Value::Ids(module_ids.to_vec()))
                        .with("show_all", !any_application),
                ],
            )
            .await?;
        Ok(json!({
            "type": "ir.actions.act_window",
            "res_model": Self::NAME,
            "res_id": wizard.ids()[0],
            "target": "new",
            "views": [[false, "form"]],
        }))
    }

    /// The installed modules uninstalling `module_ids` takes along (them
    /// included), applications first, then by sequence.
    async fn impacted(
        environment: &mut Environment,
        module_ids: &[i64],
        show_all: bool,
    ) -> Result<Vec<i64>, OrmError> {
        let names = InstalledModule::names(environment, module_ids).await?;
        let (_, impacted) = ModuleChanges::plan(environment, &[], &names)?;
        let impacted: Vec<String> = impacted.into_iter().map(|manifest| manifest.name).collect();
        let mut domain = Domain::condition("name", DomainOperator::In, json!(impacted));
        if !show_all {
            domain = domain.and(Domain::condition(
                "application",
                DomainOperator::Equal,
                true.into(),
            ));
        }
        Ok(environment
            .search(
                InstalledModule::NAME,
                &domain,
                &SearchOptions::new().order("application desc, sequence, id"),
            )
            .await?
            .ids()
            .to_vec())
    }
}
