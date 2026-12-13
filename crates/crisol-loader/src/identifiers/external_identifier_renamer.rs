use crisol_core::ExternalIdentifier;
use crisol_orm::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ExternalIdentifierRecord, ModuleDataFile};

use crate::LoaderError;

pub(crate) struct ExternalIdentifierRenamer;

impl ExternalIdentifierRenamer {
    pub(crate) const OLD_COLUMN: &'static str = "old_id";
    pub(crate) const NEW_COLUMN: &'static str = "new_id";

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
                ExternalIdentifier::parse_in(row.get(position).unwrap_or_default(), module)
                    .map_err(|error| invalid(error.to_string()))
            };
            renames.push((identifier(old_position)?, identifier(new_position)?));
        }
        Ok(renames)
    }

    pub(crate) async fn rename(
        environment: &mut Environment,
        renames: &[(ExternalIdentifier, ExternalIdentifier)],
    ) -> Result<u64, LoaderError> {
        if renames.is_empty() {
            return Ok(0);
        }
        let column = |values: Vec<&str>| {
            ColumnValues::Text(
                values
                    .into_iter()
                    .map(|value| Some(value.to_owned()))
                    .collect(),
            )
        };
        let mut parameters = SqlParameters::new();
        let old_modules = parameters.push_array(column(
            renames.iter().map(|(old, _)| old.module()).collect(),
        ));
        let old_names =
            parameters.push_array(column(renames.iter().map(|(old, _)| old.name()).collect()));
        let new_modules = parameters.push_array(column(
            renames.iter().map(|(_, new)| new.module()).collect(),
        ));
        let new_names =
            parameters.push_array(column(renames.iter().map(|(_, new)| new.name()).collect()));
        let table = SqlIdentifier::quote(ExternalIdentifierRecord::TABLE)?;
        let [module_column, name_column] = SqlIdentifier::quote_all([
            ExternalIdentifierRecord::FIELD_MODULE,
            ExternalIdentifierRecord::FIELD_NAME,
        ])?;
        let sql = format!(
            "UPDATE {table} AS identifier \
             SET {module_column} = renamed.new_module, {name_column} = renamed.new_name \
             FROM unnest({old_modules}::text[], {old_names}::text[], \
                         {new_modules}::text[], {new_names}::text[]) \
                  AS renamed(old_module, old_name, new_module, new_name) \
             WHERE identifier.{module_column} = renamed.old_module \
               AND identifier.{name_column} = renamed.old_name \
               AND NOT EXISTS (SELECT 1 FROM {table} AS taken \
                               WHERE taken.{module_column} = renamed.new_module \
                                 AND taken.{name_column} = renamed.new_name)"
        );
        Ok(environment
            .execute(SqlStatement::new(sql, parameters))
            .await?)
    }
}
