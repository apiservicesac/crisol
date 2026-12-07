use crisol_core::typed::{Many2one, One2many};
use crisol_core::{CodeTerm, CrisolError, Domain, DomainOperator, FieldValues, Value};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as Json, json};

use crate::models::{ModuleCategory, ModuleDependency, ModuleUninstall};
use crate::services::ModuleChanges;

/// `ir.module.module`: the modules of this database, with the metadata of
/// their manifest shown in the Apps screen.
#[model(
    name = "ir.module.module",
    description = "Module",
    order = "application desc, sequence, name",
    unique = "name",
    rec_name = "shortdesc"
)]
pub struct InstalledModule {
    pub id: i64,
    #[field(
        string = "Technical Name",
        help = "Unique module name",
        required,
        index
    )]
    pub name: String,
    #[field(
        string = "Module Name",
        help = "Name shown in the Apps screen",
        translate
    )]
    pub shortdesc: Option<String>,
    #[field(
        string = "Summary",
        help = "What the module does, in one line",
        translate
    )]
    pub summary: Option<String>,
    #[field(string = "Description", help = "What the module does", text, translate)]
    pub description: Option<String>,
    #[field(string = "Author", help = "Who wrote the module")]
    pub author: Option<String>,
    #[field(string = "Website", help = "Website of the module or its author")]
    pub website: Option<String>,
    #[field(string = "Installed Version", help = "Version of the installed module")]
    pub latest_version: Option<String>,
    #[field(string = "Category", help = "Application the module belongs to")]
    pub category_id: Many2one<ModuleCategory>,
    #[field(
        string = "Status",
        help = "Installation status",
        selection = [
            ("uninstallable", "Uninstallable"),
            ("uninstalled", "Not Installed"),
            ("installed", "Installed"),
            ("to upgrade", "To be upgraded"),
            ("to remove", "To be removed"),
            ("to install", "To be installed")
        ],
        default = "uninstalled",
        index
    )]
    pub state: String,
    #[field(
        string = "Dependencies",
        help = "Modules this one needs",
        inverse = "module_id"
    )]
    pub dependencies_id: One2many<ModuleDependency>,
    #[field(
        string = "Automatic Installation",
        help = "An auto-installable module is automatically installed by the system when all its \
                dependencies are satisfied. If the module has no dependency, it is always installed.",
        default = false
    )]
    pub auto_install: bool,
    #[field(
        string = "Application",
        help = "A full application rather than a technical module",
        default = false
    )]
    pub application: bool,
    #[field(
        string = "License",
        help = "License the module is published under",
        selection = [
            ("GPL-2", "GPL Version 2"),
            ("GPL-2 or any later version", "GPL-2 or later version"),
            ("GPL-3", "GPL Version 3"),
            ("GPL-3 or any later version", "GPL-3 or later version"),
            ("AGPL-3", "Affero GPL-3"),
            ("LGPL-3", "LGPL Version 3"),
            ("Other OSI approved licence", "Other OSI Approved License"),
            ("OEEL-1", "Odoo Enterprise Edition License v1.0"),
            ("OPL-1", "Odoo Proprietary License v1.0"),
            ("Other proprietary", "Other Proprietary")
        ],
        default = "LGPL-3"
    )]
    pub license: String,
    #[field(
        string = "Icon URL",
        help = "Lucide icon name shown in the Apps screen"
    )]
    pub icon: Option<String>,
    #[field(string = "Sequence", help = "Order in the Apps screen", default = 100)]
    pub sequence: i64,
}

#[methods]
impl InstalledModule {
    /// What the web client does after a module change: reload everything,
    /// menus, views and models change (Odoo's `reload` client action).
    pub const RELOAD: &'static str = "reload";
    pub const BASE: &'static str = "base";
    pub const INSTALLED: &'static str = "installed";
    pub const TO_UPGRADE: &'static str = "to upgrade";
    pub const BASE_UNINSTALL: CodeTerm =
        CodeTerm::new("base", "The `base` module cannot be uninstalled", file!());
    pub const MESSAGES: [CodeTerm; 1] = [Self::BASE_UNINSTALL];

    /// Activate: installs the modules with their dependencies once the
    /// request commits
    #[api(write)]
    async fn button_immediate_install(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let names = Self::names(environment, records.ids()).await?;
        ModuleChanges::mark(environment, &names, &[]).await?;
        Ok(Self::reload())
    }

    /// Upgrade: updates the installed modules once the request commits
    #[api(write)]
    async fn button_immediate_upgrade(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let installed = Domain::condition("id", DomainOperator::In, json!(records.ids())).and(
            Domain::condition("state", DomainOperator::Equal, json!(Self::INSTALLED)),
        );
        let marked = environment
            .as_superuser(async |environment| Self::mark_upgrade(environment, &installed).await)
            .await;
        marked?;
        Ok(Self::reload())
    }

    /// Uninstall: the confirmation listing the modules that go too
    #[api(write)]
    async fn button_uninstall_wizard(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let names = Self::names(environment, records.ids()).await?;
        if names.iter().any(|name| name == Self::BASE) {
            return Err(OrmError::Core(CrisolError::Validation(
                Self::BASE_UNINSTALL.source.to_owned(),
            )));
        }
        ModuleUninstall::open(environment, records.ids()).await
    }
}

impl InstalledModule {
    /// Technical names of modules by id.
    pub async fn names(
        environment: &mut Environment,
        ids: &[i64],
    ) -> Result<Vec<String>, OrmError> {
        Ok(environment
            .browse(Self::NAME, ids.to_vec())
            .read(environment, &["name"])
            .await?
            .iter()
            .filter_map(|row| row.get("name").and_then(Value::as_text).map(str::to_owned))
            .collect())
    }

    async fn mark_upgrade(
        environment: &mut Environment,
        installed: &Domain,
    ) -> Result<(), OrmError> {
        environment
            .search(Self::NAME, installed, &SearchOptions::new())
            .await?
            .write(
                environment,
                FieldValues::new().with("state", Self::TO_UPGRADE),
            )
            .await
    }

    fn reload() -> Json {
        json!({ "type": "ir.actions.client", "tag": Self::RELOAD })
    }
}
