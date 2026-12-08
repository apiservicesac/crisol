use std::fmt::Write;

use crisol_core::{Domain, FieldKind, Value};
use sqlx::Row;

use super::{CompanyRule, HierarchyResolver};
use crate::access::{Operation, ReadAccess, RecordGuard, SearchPaths};
use crate::sql::{
    DomainCompiler, OrderClause, SqlFragment, SqlIdentifier, SqlParameters, SqlStatement,
};
use crate::{Environment, OrmError, SearchOptions};

/// Runs searches: one SELECT of ids with the domain, the company rule and,
/// when access is enforced, the user's read rule.
pub(crate) struct SearchExecutor;

impl SearchExecutor {
    pub(crate) const ALIAS: &'static str = "t0";
    pub(crate) const ACTIVE_FIELD: &'static str = "active";

    pub(crate) async fn search(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        options: &SearchOptions,
    ) -> Result<Vec<i64>, OrmError> {
        let access =
            Self::read_access(environment, model, domain, options.order.as_deref()).await?;
        let domain = &HierarchyResolver::resolve(environment, model, domain).await?;
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let condition = Self::condition(
            environment,
            model,
            domain,
            options.include_archived,
            &access,
            &mut parameters,
        )?;
        let language = environment.context().language().to_owned();
        let mut order_clause = OrderClause::new(&registry, &mut parameters, &language);
        let order = order_clause.compile(
            schema,
            Self::ALIAS,
            options.order.as_deref().unwrap_or(&schema.order),
        )?;
        let joins = order_clause.joins();
        let mut sql = format!(
            "SELECT {}.\"id\" FROM {} {}{joins} WHERE {condition} ORDER BY {order}",
            Self::ALIAS,
            SqlIdentifier::quote(&schema.table)?,
            Self::ALIAS
        );
        if let Some(limit) = options.limit {
            let _ = write!(
                sql,
                " LIMIT {}",
                parameters.push_value(&crisol_core::FieldKind::Integer, &limit.into())?
            );
        }
        if let Some(offset) = options.offset {
            let _ = write!(
                sql,
                " OFFSET {}",
                parameters.push_value(&crisol_core::FieldKind::Integer, &offset.into())?
            );
        }
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }

    /// Counts the matching records; with `limit`, stops counting there
    /// (Odoo's `search_count(limit=)`), so a count over a large table
    /// costs no more than reading that many ids.
    pub(crate) async fn count(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        include_archived: bool,
        limit: Option<i64>,
    ) -> Result<i64, OrmError> {
        let access = Self::read_access(environment, model, domain, None).await?;
        let domain = &HierarchyResolver::resolve(environment, model, domain).await?;
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut parameters = SqlParameters::new();
        let condition = Self::condition(
            environment,
            model,
            domain,
            include_archived,
            &access,
            &mut parameters,
        )?;
        let table = SqlIdentifier::quote(&schema.table)?;
        let sql = match limit {
            Some(limit) => {
                let limit = parameters.push_value(&FieldKind::Integer, &Value::Integer(limit))?;
                format!(
                    "SELECT count(*) FROM (SELECT 1 FROM {table} {} WHERE {condition} LIMIT {limit}) counted",
                    Self::ALIAS
                )
            }
            None => format!(
                "SELECT count(*) FROM {table} {} WHERE {condition}",
                Self::ALIAS
            ),
        };
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        Ok(rows[0].try_get::<i64, _>(0)?)
    }

    /// When access is enforced: fails unless the user may read the model
    /// and search on the fields used (at any segment of a path, in `any`
    /// subdomains, behind related fields and in the order, each against
    /// the model it belongs to), and returns the read rules of the model
    /// and of the models the domain enters through relations.
    pub(crate) async fn read_access(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        order: Option<&str>,
    ) -> Result<ReadAccess, OrmError> {
        let rules = RecordGuard::rules(environment, model, &[Operation::READ]).await?;
        let mut access = ReadAccess::new(
            rules
                .first()
                .and_then(|rule| rule.record_predicate())
                .cloned(),
        );
        if !environment.enforces_access() {
            return Ok(access);
        }
        let registry = environment.registry().clone();
        let paths = SearchPaths::collect(&registry, model, domain, order);
        for (path_model, field_name) in paths.fields() {
            if let Some(field_access) = environment.field_access(path_model).await?
                && field_access.is_hidden(field_name)
            {
                return Err(field_access.denied(field_name));
            }
        }
        for comodel in paths.comodels() {
            let predicate = match environment.access_rule(comodel, Operation::READ).await? {
                Some(rule) if !rule.allowed => Some(SqlFragment::constant(false)),
                Some(rule) => rule.record_predicate().cloned(),
                None => None,
            };
            access.relate(comodel, predicate);
        }
        access.enforce(environment.context().company_ids());
        Ok(access)
    }

    pub(crate) fn condition(
        environment: &Environment,
        model: &str,
        domain: &Domain,
        include_archived: bool,
        access: &ReadAccess,
        parameters: &mut SqlParameters,
    ) -> Result<String, OrmError> {
        let registry = environment.registry();
        let schema = registry.model(model)?;
        let hides_archived = !include_archived
            && environment.context().active_test()
            && !domain.mentions(Self::ACTIVE_FIELD)
            && schema
                .field(Self::ACTIVE_FIELD)
                .is_ok_and(|field| field.kind == FieldKind::Boolean);
        let domain = &if hides_archived {
            domain
                .clone()
                .and(Domain::equal(Self::ACTIVE_FIELD, true.into()))
        } else {
            domain.clone()
        };
        let mut condition =
            DomainCompiler::new(registry, parameters, environment.context().language())
                .with_read_access(access)
                .compile(schema, Self::ALIAS, domain)?;
        if let Some(rule) = CompanyRule::condition(
            schema,
            Self::ALIAS,
            environment.context().company_ids(),
            parameters,
        )? {
            condition = format!("{condition} AND {rule}");
        }
        if let Some(predicate) = access.record_predicate() {
            condition = format!(
                "{condition} AND COALESCE(({}), FALSE)",
                parameters.append(predicate, Self::ALIAS)
            );
        }
        Ok(condition)
    }
}
