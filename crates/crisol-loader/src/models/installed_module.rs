use crisol_core::Value;
use crisol_core::typed::{Many2one, One2many};
use crisol_macros::model;
use crisol_orm::{Environment, ModuleState, OrmError};

use crate::{ModuleCategory, ModuleDependency};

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
        selection,
        default = ModuleState::Uninstalled,
        index
    )]
    pub state: ModuleState,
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

impl InstalledModule {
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
}
