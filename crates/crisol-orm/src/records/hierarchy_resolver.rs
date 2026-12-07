use std::collections::BTreeSet;

use crisol_core::{CrisolError, Domain, DomainCondition, DomainOperator, FieldKind};
use serde_json::{Value as Json, json};
use sqlx::Row;

use super::ParentPathMaintainer;
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

/// Rewrites `child_of` and `parent_of` conditions before a search compiles:
/// the paths of the given ids are read (one query per condition), then
/// `child_of` becomes `parent_path =like '1/5/%'` (an indexed prefix search)
/// and `parent_of` becomes `id in [ancestors]`. On a relational field the
/// hierarchy is the comodel's: `('categ_id', 'child_of', 5)`.
pub(crate) struct HierarchyResolver;

impl HierarchyResolver {
    pub(crate) async fn resolve(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
    ) -> Result<Domain, OrmError> {
        if !Self::has_hierarchy_condition(domain) {
            return Ok(domain.clone());
        }
        Box::pin(Self::rewrite(environment, model, domain)).await
    }

    fn has_hierarchy_condition(domain: &Domain) -> bool {
        match domain {
            Domain::True | Domain::False => false,
            Domain::And(terms) | Domain::Or(terms) => {
                terms.iter().any(Self::has_hierarchy_condition)
            }
            Domain::Not(term) => Self::has_hierarchy_condition(term),
            Domain::Condition(condition) => matches!(
                condition.operator,
                DomainOperator::ChildOf | DomainOperator::ParentOf
            ),
        }
    }

    async fn rewrite(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
    ) -> Result<Domain, OrmError> {
        Ok(match domain {
            Domain::And(terms) | Domain::Or(terms) => {
                let mut rewritten = Vec::with_capacity(terms.len());
                for term in terms {
                    rewritten.push(Box::pin(Self::rewrite(environment, model, term)).await?);
                }
                if matches!(domain, Domain::And(_)) {
                    Domain::And(rewritten)
                } else {
                    Domain::Or(rewritten)
                }
            }
            Domain::Not(term) => Domain::Not(Box::new(
                Box::pin(Self::rewrite(environment, model, term)).await?,
            )),
            Domain::Condition(condition)
                if matches!(
                    condition.operator,
                    DomainOperator::ChildOf | DomainOperator::ParentOf
                ) =>
            {
                Self::condition(environment, model, condition).await?
            }
            other => other.clone(),
        })
    }

    async fn condition(
        environment: &mut Environment,
        model: &str,
        condition: &DomainCondition,
    ) -> Result<Domain, OrmError> {
        let registry = environment.registry().clone();
        let (hierarchy, prefix) = Self::hierarchy(&registry, model, &condition.path)?;
        let schema = registry.model(&hierarchy)?;
        if schema.parent_store.is_none() {
            return Err(CrisolError::InvalidDomain(format!(
                "`{}` needs `{hierarchy}` to have parent_store",
                condition.operator.symbol()
            ))
            .into());
        }
        let ids = Self::ids(&condition.value)?;
        let paths = Self::paths(environment, schema, &ids).await?;
        let resolved = match condition.operator {
            DomainOperator::ChildOf => {
                let prefixes: Vec<Domain> = paths
                    .iter()
                    .map(|path| {
                        Domain::condition(
                            ModelSchema::PARENT_PATH,
                            DomainOperator::RawLike,
                            json!(format!("{path}%")),
                        )
                    })
                    .collect();
                match prefixes.len() {
                    0 => Domain::False,
                    1 => prefixes.into_iter().next().unwrap_or(Domain::False),
                    _ => Domain::Or(prefixes),
                }
            }
            _ => {
                let ancestors: BTreeSet<i64> = paths
                    .iter()
                    .flat_map(|path| ParentPathMaintainer::ids_of(path))
                    .collect();
                Domain::condition(ModelSchema::ID, DomainOperator::In, json!(ancestors))
            }
        };
        Ok(match prefix.is_empty() {
            true => resolved,
            false => Domain::condition(&prefix.join("."), DomainOperator::Any, resolved.to_json()),
        })
    }

    /// The hierarchical model and the relational path leading to it.
    fn hierarchy(
        registry: &crate::Registry,
        model: &str,
        path: &[String],
    ) -> Result<(String, Vec<String>), OrmError> {
        let mut current = registry.model(model)?;
        for (position, name) in path.iter().enumerate() {
            let is_last = position + 1 == path.len();
            if is_last && name == ModelSchema::ID {
                return Ok((current.name.clone(), path[..position].to_vec()));
            }
            let field = current.field(name)?;
            let comodel = field.kind.comodel().ok_or_else(|| {
                CrisolError::InvalidDomain(format!(
                    "`{name}` is not a relation: hierarchy operators need `id` or a relational field"
                ))
            })?;
            if is_last {
                if matches!(field.kind, FieldKind::One2many { .. }) {
                    return Err(CrisolError::InvalidDomain(format!(
                        "hierarchy operators are not supported on the one2many `{name}`"
                    ))
                    .into());
                }
                return Ok((comodel.to_owned(), path.to_vec()));
            }
            current = registry.model(comodel)?;
        }
        Err(CrisolError::InvalidDomain("empty hierarchy condition".to_owned()).into())
    }

    fn ids(value: &Json) -> Result<Vec<i64>, CrisolError> {
        let invalid =
            || CrisolError::InvalidDomain(format!("hierarchy operators take ids, not {value}"));
        match value {
            Json::Number(number) => Ok(vec![number.as_i64().ok_or_else(invalid)?]),
            Json::Array(items) => items
                .iter()
                .map(|item| item.as_i64().ok_or_else(invalid))
                .collect(),
            Json::Bool(false) | Json::Null => Ok(Vec::new()),
            _ => Err(invalid()),
        }
    }

    async fn paths(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
    ) -> Result<Vec<String>, OrmError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT {} FROM {} WHERE \"id\" = ANY({placeholder}) AND {} IS NOT NULL",
            SqlIdentifier::quote(ModelSchema::PARENT_PATH)?,
            SqlIdentifier::quote(&schema.table)?,
            SqlIdentifier::quote(ModelSchema::PARENT_PATH)?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<String, _>(0).map_err(OrmError::from))
            .collect()
    }
}
