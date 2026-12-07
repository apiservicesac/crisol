use crisol_core::ModuleManifest;
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};

use crate::models::{DocumentLayout, ReportLayout};

/// Registers the report layouts, their templates and the Document Layout
/// wizard of General Settings ▸ Companies.
pub struct WebModule;

impl WebModule {
    pub const NAME: &'static str = "web";
    pub const DEPENDS: [&'static str; 1] = ["base"];
}

impl Module for WebModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(
            Self::NAME,
            env!("CARGO_PKG_VERSION"),
            "Document layouts of the printed reports",
        )
        .depends(&Self::DEPENDS)
        .auto_install()
        .shortdesc("Web")
        .description("The layouts of printed documents and the Configure Document Layout wizard.")
        .author("Crisol")
        .category("Hidden")
        .license("Other OSI approved licence")
        .icon("printer")
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(ReportLayout::definition());
        registry.model(DocumentLayout::definition().onchange(
            &DocumentLayout::ONCHANGE_FIELDS,
            DocumentLayout::ONCHANGE_METHOD,
        ));
        DocumentLayout::register_methods(registry);
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![
            ModuleDataFile::new(
                "security/web_security.xml",
                include_str!("../security/web_security.xml"),
            ),
            ModuleDataFile::new(
                "views/report_templates.xml",
                include_str!("../views/report_templates.xml"),
            ),
            ModuleDataFile::new(
                "data/report_layout_data.xml",
                include_str!("../data/report_layout_data.xml"),
            ),
            ModuleDataFile::new(
                "views/base_document_layout_views.xml",
                include_str!("../views/base_document_layout_views.xml"),
            ),
        ]
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        vec![
            ModuleTranslationFile::new("i18n/es.po", include_str!("../i18n/es.po")),
            ModuleTranslationFile::new("i18n/es_419.po", include_str!("../i18n/es_419.po")),
            ModuleTranslationFile::new("i18n/web.pot", include_str!("../i18n/web.pot")),
        ]
    }
}
