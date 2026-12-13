use crisol_core::{CrisolError, FieldKind};

use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

pub(crate) struct Many2manyTable {
    relation: String,
    column: String,
    comodel_column: String,
}

impl Many2manyTable {
    pub(crate) fn of(schema: &ModelSchema, field_name: &str) -> Result<Self, OrmError> {
        let FieldKind::Many2many {
            relation,
            column,
            comodel_column,
            ..
        } = &schema.field(field_name)?.kind
        else {
            return Err(CrisolError::Internal(format!(
                "`{}.{field_name}` is not a many2many",
                schema.name
            ))
            .into());
        };
        Ok(Self {
            relation: SqlIdentifier::quote(relation)?,
            column: SqlIdentifier::quote(column)?,
            comodel_column: SqlIdentifier::quote(comodel_column)?,
        })
    }

    pub(crate) async fn link(
        &self,
        environment: &mut Environment,
        owners: &[i64],
        targets: &[i64],
    ) -> Result<(), OrmError> {
        if owners.is_empty() {
            return Ok(());
        }
        let (relation, column, comodel_column) =
            (&self.relation, &self.column, &self.comodel_column);
        let mut parameters = SqlParameters::new();
        let owners = parameters.push_ids(owners);
        let targets = parameters.push_ids(targets);
        let sql = format!(
            "INSERT INTO {relation} ({column}, {comodel_column}) \
             SELECT * FROM unnest({owners}, {targets}) ON CONFLICT DO NOTHING"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    pub(crate) async fn replace(
        &self,
        environment: &mut Environment,
        owners: &[i64],
        linked: &[i64],
    ) -> Result<(), OrmError> {
        let (relation, column) = (&self.relation, &self.column);
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(owners);
        let delete = format!("DELETE FROM {relation} WHERE {column} = ANY({placeholder})");
        environment
            .execute(SqlStatement::new(delete, parameters))
            .await?;
        let pairs: (Vec<i64>, Vec<i64>) = owners
            .iter()
            .flat_map(|owner| linked.iter().map(move |target| (*owner, *target)))
            .unzip();
        self.link(environment, &pairs.0, &pairs.1).await
    }
}
