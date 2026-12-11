use crisol_orm::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModuleDataFile};

use crate::{ExternalIdentifier, LoaderError};

/// Renames external identifiers in `ir.model.data` before the data files
/// load (Odoo's `rename_xmlid` in a pre-migration): the row keeps its
/// `res_id`, so the record and everything linked to it stay, and the data
/// file then finds the record under its new name instead of creating a new
/// one while the orphan cleanup deletes the old one. An old identifier that
/// is not in the database, or whose new name is already taken, is left as
/// it is.
pub(crate) struct ExternalIdentifierRenamer;

impl ExternalIdentifierRenamer {
    pub(crate) const TABLE: &'static str = "ir_model_data";
    pub(crate) const OLD_COLUMN: &'static str = "old_id";
    pub(crate) const NEW_COLUMN: &'static str = "new_id";

    /// Reads a CSV file with the columns `old_id,new_id`; identifiers
    /// without a module belong to `module`.
    pub(crate) fn read(
        module: &str,
        file: &ModuleDataFile,
    ) -> Result<Vec<(ExternalIdentifier, ExternalIdentifier)>, LoaderError> {
        let invalid = |reason: String| LoaderError::File {
            path: format!("{module}/{}", file.path),
            reason,
        };
        let mut reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(file.content.as_bytes());
        let headers = reader
            .headers()
            .map_err(|error| invalid(error.to_string()))?
            .clone();
        let position = |column: &str| {
            headers
                .iter()
                .position(|header| header == column)
                .ok_or_else(|| invalid(format!("missing `{column}` column")))
        };
        let (old_position, new_position) =
            (position(Self::OLD_COLUMN)?, position(Self::NEW_COLUMN)?);
        let mut renames = Vec::new();
        for row in reader.records() {
            let row = row.map_err(|error| invalid(error.to_string()))?;
            let identifier = |position: usize| {
                ExternalIdentifier::parse(row.get(position).unwrap_or_default(), module)
                    .map_err(|error| invalid(error.to_string()))
            };
            renames.push((identifier(old_position)?, identifier(new_position)?));
        }
        Ok(renames)
    }

    /// Applies the renames in one statement; returns how many identifiers
    /// took their new name.
    pub(crate) async fn rename(
        environment: &mut Environment,
        renames: &[(ExternalIdentifier, ExternalIdentifier)],
    ) -> Result<u64, LoaderError> {
        if renames.is_empty() {
            return Ok(0);
        }
        let column = |values: Vec<&String>| {
            ColumnValues::Text(
                values
                    .into_iter()
                    .map(|value| Some(value.clone()))
                    .collect(),
            )
        };
        let mut parameters = SqlParameters::new();
        let old_modules =
            parameters.push_array(column(renames.iter().map(|(old, _)| &old.module).collect()));
        let old_names =
            parameters.push_array(column(renames.iter().map(|(old, _)| &old.name).collect()));
        let new_modules =
            parameters.push_array(column(renames.iter().map(|(_, new)| &new.module).collect()));
        let new_names =
            parameters.push_array(column(renames.iter().map(|(_, new)| &new.name).collect()));
        let table = SqlIdentifier::quote(Self::TABLE)?;
        let sql = format!(
            "UPDATE {table} AS identifier \
             SET \"module\" = renamed.new_module, \"name\" = renamed.new_name \
             FROM unnest({old_modules}::text[], {old_names}::text[], \
                         {new_modules}::text[], {new_names}::text[]) \
                  AS renamed(old_module, old_name, new_module, new_name) \
             WHERE identifier.\"module\" = renamed.old_module \
               AND identifier.\"name\" = renamed.old_name \
               AND NOT EXISTS (SELECT 1 FROM {table} AS taken \
                               WHERE taken.\"module\" = renamed.new_module \
                                 AND taken.\"name\" = renamed.new_name)"
        );
        Ok(environment
            .execute(SqlStatement::new(sql, parameters))
            .await?)
    }
}
