use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_orm::{Environment, ModelSchema, SearchOptions};
use serde_json::json;

use crate::{LoaderError, TranslationCatalog, TranslationImporter, TranslationOverwrite};

pub struct LanguageInstaller;

impl LanguageInstaller {
    pub const LANGUAGE_MODEL: &'static str = "res.lang";

    pub async fn active_codes(environment: &mut Environment) -> Result<Vec<String>, LoaderError> {
        let rows = environment
            .search_read(
                Self::LANGUAGE_MODEL,
                &Domain::all(),
                &["code"],
                &SearchOptions::new().order(Order::by("id")),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| row.get("code").and_then(Value::as_text))
            .map(str::to_owned)
            .collect())
    }

    pub async fn install(
        environment: &mut Environment,
        catalog: &TranslationCatalog,
        codes: &[String],
        overwrite: TranslationOverwrite,
    ) -> Result<(), LoaderError> {
        let domain = Domain::is_in("code", json!(codes));
        let found = environment
            .search_read(
                Self::LANGUAGE_MODEL,
                &domain,
                &["code"],
                &SearchOptions::new().include_archived(),
            )
            .await?;
        let missing: Vec<&str> = codes
            .iter()
            .map(String::as_str)
            .filter(|code| {
                !found
                    .iter()
                    .any(|row| row.get("code").and_then(Value::as_text) == Some(code))
            })
            .collect();
        if !missing.is_empty() {
            return Err(LoaderError::UnknownLanguage(missing.join(", ")));
        }
        let ids = found
            .iter()
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect();
        environment
            .browse(Self::LANGUAGE_MODEL, ids)
            .write(
                environment,
                FieldValues::new().with(ModelSchema::ACTIVE, true),
            )
            .await?;
        let modules = environment.registry().module_order().to_vec();
        Self::load_terms(environment, catalog, &modules, codes, overwrite).await
    }

    pub(crate) async fn load_terms(
        environment: &mut Environment,
        catalog: &TranslationCatalog,
        modules: &[String],
        codes: &[String],
        overwrite: TranslationOverwrite,
    ) -> Result<(), LoaderError> {
        let mut importer = TranslationImporter::new();
        for module in modules {
            let Some(translations) = catalog.module(module) else {
                continue;
            };
            for code in codes {
                for file in translations.chain(code) {
                    importer.load(file, code);
                }
            }
        }
        if importer.is_empty() {
            return Ok(());
        }
        importer.save(environment, overwrite).await
    }
}
