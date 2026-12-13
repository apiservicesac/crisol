use std::collections::BTreeSet;

use crisol_core::{CrisolError, Domain, DomainCondition, DomainOperator, FieldKind, FieldPath};
use serde_json::{Value as Json, json};
use sqlx::Row;

use crate::records::ParentPathMaintainer;
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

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
                Domain::is_in(ModelSchema::ID, json!(ancestors))
            }
        };
        Ok(match prefix {
            None => resolved,
            Some(prefix) => {
                Domain::condition(prefix.as_str(), DomainOperator::Any, resolved.to_json())
            }
        })
    }

    fn hierarchy(
        registry: &crate::Registry,
        model: &str,
        path: &FieldPath,
    ) -> Result<(String, Option<FieldPath>), OrmError> {
        let mut current = registry.model(model)?;
        for link in path.links() {
            current = registry.model(Self::comodel(current, link)?)?;
        }
        let name = path.last();
        if name == ModelSchema::ID {
            return Ok((current.name.clone(), path.before_last()));
        }
        let comodel = Self::comodel(current, name)?;
        if matches!(current.field(name)?.kind, FieldKind::One2many { .. }) {
            return Err(CrisolError::InvalidDomain(format!(
                "hierarchy operators are not supported on the one2many `{name}`"
            ))
            .into());
        }
        Ok((comodel.to_owned(), Some(path.clone())))
    }

    fn comodel<'a>(schema: &'a ModelSchema, name: &str) -> Result<&'a str, CrisolError> {
        schema.field(name)?.kind.comodel().ok_or_else(|| {
            CrisolError::InvalidDomain(format!(
                "`{name}` is not a relation: hierarchy operators need `id` or a relational field"
            ))
        })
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
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "SELECT {} FROM {} WHERE {id_column} = ANY({placeholder}) AND {} IS NOT NULL",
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
