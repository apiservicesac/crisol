use crisol_loader::TranslationExporter;
use crisol_orm::RegistryBuilder;
use crisol_server::ServerMessages;

use crate::module_catalog::ModuleCatalog;

pub(crate) struct TranslationExportCommand;

impl TranslationExportCommand {
    pub(crate) fn run(
        catalog: &ModuleCatalog,
        module_name: &str,
        language: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let modules = catalog.modules();
        let registry = RegistryBuilder::build(&modules, &[module_name.to_owned()])?;
        if !registry
            .module_order()
            .iter()
            .any(|name| name == module_name)
        {
            return Err(format!("unknown module `{module_name}`").into());
        }
        let mut code_terms = ServerMessages::ALL.to_vec();
        code_terms.extend(modules.iter().flat_map(|module| module.code_terms()));
        print!(
            "{}",
            TranslationExporter::export(&registry, &modules, module_name, &code_terms, language)?
        );
        Ok(())
    }
}
