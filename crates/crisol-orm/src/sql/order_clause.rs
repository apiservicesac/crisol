use crisol_core::{CrisolError, FieldDefinition, FieldPath, NullsPosition, Order, OrderDirection};

use super::{SqlIdentifier, SqlParameters, TranslatedText};
use crate::{ModelSchema, Registry};

pub(crate) struct OrderClause<'a> {
    registry: &'a Registry,
    parameters: &'a mut SqlParameters,
    language: &'a str,
    joins: Vec<(FieldPath, String)>,
    join_sql: Vec<String>,
}

impl<'a> OrderClause<'a> {
    pub(crate) const JOIN_ALIAS_PREFIX: &'static str = "o";

    pub(crate) fn new(
        registry: &'a Registry,
        parameters: &'a mut SqlParameters,
        language: &'a str,
    ) -> Self {
        Self {
            registry,
            parameters,
            language,
            joins: Vec::new(),
            join_sql: Vec::new(),
        }
    }

    pub(crate) fn compile(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        order: &Order,
    ) -> Result<String, CrisolError> {
        let mut terms = Vec::new();
        for term in order.terms() {
            let column = self.column(schema, alias, schema.field(&term.field_name)?)?;
            let direction = match term.direction {
                OrderDirection::Ascending => "ASC",
                OrderDirection::Descending => "DESC",
            };
            let nulls = match term.nulls {
                None => "",
                Some(NullsPosition::First) => " NULLS FIRST",
                Some(NullsPosition::Last) => " NULLS LAST",
            };
            terms.push(format!("{column} {direction}{nulls}"));
        }
        if !order.sorts_by(ModelSchema::ID) {
            terms.push(format!(
                "{} ASC",
                SqlIdentifier::qualified(alias, ModelSchema::ID)?
            ));
        }
        Ok(terms.join(", "))
    }

    pub(crate) fn joins(&self) -> String {
        self.join_sql
            .iter()
            .map(|join| format!(" {join}"))
            .collect()
    }

    fn column(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        field: &FieldDefinition,
    ) -> Result<String, CrisolError> {
        if let Some(related) = field.related.as_ref().filter(|related| !related.stored) {
            let (target_schema, target_alias) = self.join_path(schema, alias, &related.path)?;
            let target = target_schema.field(related.path.last())?;
            return self.column(target_schema, &target_alias, target);
        }
        if !field.has_column() {
            return Err(CrisolError::InvalidOrder(format!(
                "cannot order by `{}`",
                field.name
            )));
        }
        let column = SqlIdentifier::qualified(alias, &field.name)?;
        Ok(if field.translation.is_translated() {
            TranslatedText::expression(&column, self.language, self.parameters)
        } else {
            column
        })
    }

    fn join_path(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        path: &FieldPath,
    ) -> Result<(&'a ModelSchema, String), CrisolError> {
        let mut current = self.registry.model(&schema.name)?;
        let mut current_alias = alias.to_owned();
        let mut walked: Option<FieldPath> = None;
        for link in path.links() {
            let hop = current.field(link)?;
            let comodel = hop.kind.comodel().ok_or_else(|| {
                CrisolError::InvalidOrder(format!("`{}` is not a many2one", hop.name))
            })?;
            let target = self.registry.model(comodel)?;
            let prefix = walked.map_or_else(|| FieldPath::new(link), |walked| walked.then(link));
            let known = self
                .joins
                .iter()
                .find(|(joined, _)| joined == &prefix)
                .map(|(_, joined_alias)| joined_alias.clone());
            current_alias = match known {
                Some(joined_alias) => joined_alias,
                None => {
                    let join_alias = format!("{}{}", Self::JOIN_ALIAS_PREFIX, self.joins.len() + 1);
                    let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
                    self.join_sql.push(format!(
                        "LEFT JOIN {} {join_alias} ON {join_alias}.{id_column} = {}",
                        SqlIdentifier::quote(&target.table)?,
                        SqlIdentifier::qualified(&current_alias, &hop.name)?
                    ));
                    self.joins.push((prefix.clone(), join_alias.clone()));
                    join_alias
                }
            };
            current = target;
            walked = Some(prefix);
        }
        Ok((current, current_alias))
    }
}
