use crisol_core::{CrisolError, FieldValues};
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{Environment, Operation, OrmError};

use super::{ImportConverter, ImportFields, ImportRowError};

pub struct ImportExecutor;

pub struct ImportOutcome {
    pub ids: Vec<i64>,
    pub errors: Vec<ImportRowError>,
}

impl ImportExecutor {
    const ALL: &'static str = "base_import_all";
    const ROW: &'static str = "base_import_row";

    pub async fn run(
        environment: &mut Environment,
        model: &str,
        columns: &[Option<String>],
        rows: &[Vec<String>],
        first_row: usize,
        dry_run: bool,
    ) -> Result<ImportOutcome, OrmError> {
        environment
            .ensure_operation(model, &Operation::Import, &[])
            .await?;
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let importable: Vec<String> = ImportFields::importable(schema)
            .iter()
            .map(|field| field.name.clone())
            .collect();
        let mut converter = ImportConverter::new();
        let mut outcome = ImportOutcome {
            ids: Vec::new(),
            errors: Vec::new(),
        };
        Self::savepoint(environment, "SAVEPOINT", Self::ALL).await?;
        for (index, row) in rows.iter().enumerate() {
            let number = first_row + index;
            let mut values = FieldValues::new();
            let mut failed = false;
            for (column, field_name) in columns.iter().enumerate() {
                let Some(field_name) = field_name.as_ref().filter(|name| importable.contains(name))
                else {
                    continue;
                };
                let field = schema.field(field_name)?;
                let cell = row.get(column).map(String::as_str).unwrap_or_default();
                match converter.value(environment, field, cell).await {
                    Ok(Some(value)) => values.insert(field_name, value),
                    Ok(None) => {}
                    Err(error) => {
                        failed = true;
                        outcome.errors.push(ImportRowError {
                            row: number,
                            field: Some(field_name.clone()),
                            message: Self::message(error),
                        });
                    }
                }
            }
            if failed {
                continue;
            }
            Self::savepoint(environment, "SAVEPOINT", Self::ROW).await?;
            match environment.create(model, vec![values]).await {
                Ok(created) => {
                    Self::savepoint(environment, "RELEASE SAVEPOINT", Self::ROW).await?;
                    outcome.ids.extend(created.ids());
                }
                Err(error) => {
                    Self::savepoint(environment, "ROLLBACK TO SAVEPOINT", Self::ROW).await?;
                    outcome.errors.push(ImportRowError {
                        row: number,
                        field: None,
                        message: Self::message(error),
                    });
                }
            }
        }
        if dry_run || !outcome.errors.is_empty() {
            Self::savepoint(environment, "ROLLBACK TO SAVEPOINT", Self::ALL).await?;
            if !dry_run {
                outcome.ids.clear();
            }
        }
        Self::savepoint(environment, "RELEASE SAVEPOINT", Self::ALL).await?;
        Ok(outcome)
    }

    fn message(error: OrmError) -> String {
        match error {
            OrmError::Core(CrisolError::UserError(message) | CrisolError::Validation(message)) => {
                message
            }
            other => other.to_string(),
        }
    }

    async fn savepoint(
        environment: &mut Environment,
        command: &str,
        name: &str,
    ) -> Result<(), OrmError> {
        environment
            .execute(SqlStatement::without_parameters(format!(
                "{command} {}",
                SqlIdentifier::quote(name)?
            )))
            .await?;
        Ok(())
    }
}
