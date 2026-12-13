use std::borrow::Cow;

use crisol_core::{CrisolError, Domain, FieldKind, Order};
use sqlx::Row;

use crate::access::{Operation, ReadAccess, RecordGuard, SearchPaths};
use crate::records::{CompanyRule, HierarchyResolver};
use crate::sql::TableAlias;
use crate::sql::{
    DomainCompiler, OrderClause, SqlFragment, SqlIdentifier, SqlParameters, SqlStatement,
};
use crate::{Environment, ModelSchema, OrmError, SearchOptions};

pub(crate) struct SearchExecutor;

impl SearchExecutor {
    pub(crate) async fn search(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        options: &SearchOptions,
    ) -> Result<Vec<i64>, OrmError> {
        let mut parameters = SqlParameters::new();
        let condition = Self::planned_condition(
            environment,
            model,
            domain,
            options.order.as_ref(),
            options.include_archived,
            &mut parameters,
        )
        .await?;
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let language = environment.context().language().to_owned();
        let mut order_clause = OrderClause::new(&registry, &mut parameters, &language);
        let order = order_clause.compile(
            schema,
            TableAlias::SEARCH,
            options.order.as_ref().unwrap_or(&schema.order),
        )?;
        let joins = order_clause.joins();
        let limit = options.limit.map_or_else(String::new, |limit| {
            format!(" LIMIT {}", parameters.push_integer(limit))
        });
        let offset = options.offset.map_or_else(String::new, |offset| {
            format!(" OFFSET {}", parameters.push_integer(offset))
        });
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "SELECT {}.{id_column} FROM {} {}{joins} WHERE {condition} ORDER BY {order}{limit}{offset}",
            TableAlias::SEARCH,
            SqlIdentifier::quote(&schema.table)?,
            TableAlias::SEARCH
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }

    pub(crate) async fn count(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        options: &SearchOptions,
    ) -> Result<i64, OrmError> {
        let mut parameters = SqlParameters::new();
        let condition = Self::planned_condition(
            environment,
            model,
            domain,
            None,
            options.include_archived,
            &mut parameters,
        )
        .await?;
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let table = SqlIdentifier::quote(&schema.table)?;
        let sql = match options.count_limit {
            Some(limit) => {
                let limit = parameters.push_integer(limit);
                format!(
                    "SELECT count(*) FROM (SELECT 1 FROM {table} {} WHERE {condition} LIMIT {limit}) counted",
                    TableAlias::SEARCH
                )
            }
            None => format!(
                "SELECT count(*) FROM {table} {} WHERE {condition}",
                TableAlias::SEARCH
            ),
        };
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let row = rows
            .first()
            .ok_or_else(|| CrisolError::Internal("a count answered no row".to_owned()))?;
        Ok(row.try_get::<i64, _>(0)?)
    }

    async fn planned_condition(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        order: Option<&Order>,
        include_archived: bool,
        parameters: &mut SqlParameters,
    ) -> Result<String, OrmError> {
        let access = Self::read_access(environment, model, domain, order).await?;
        let domain = HierarchyResolver::resolve(environment, model, domain).await?;
        Self::condition(
            environment,
            model,
            &domain,
            include_archived,
            &access,
            parameters,
        )
    }

    pub(crate) async fn read_access(
        environment: &mut Environment,
        model: &str,
        domain: &Domain,
        order: Option<&Order>,
    ) -> Result<ReadAccess, OrmError> {
        let rules = RecordGuard::rules(environment, model, &[Operation::Read]).await?;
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
            let predicate = match environment.access_rule(comodel, &Operation::Read).await? {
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
            && !domain.mentions(ModelSchema::ACTIVE)
            && schema
                .field(ModelSchema::ACTIVE)
                .is_ok_and(|field| field.kind == FieldKind::Boolean);
        let domain = if hides_archived {
            Cow::Owned(
                domain
                    .clone()
                    .and(Domain::equal(ModelSchema::ACTIVE, true.into())),
            )
        } else {
            Cow::Borrowed(domain)
        };
        let mut condition =
            DomainCompiler::new(registry, parameters, environment.context().language())
                .with_read_access(access)
                .compile(schema, TableAlias::SEARCH, &domain)?;
        if let Some(rule) = CompanyRule::condition(
            schema,
            TableAlias::SEARCH,
            environment.context().company_ids(),
            parameters,
        )? {
            condition = format!("{condition} AND {rule}");
        }
        if let Some(predicate) = access.record_predicate() {
            condition = format!(
                "{condition} AND COALESCE(({}), FALSE)",
                parameters.append(predicate, TableAlias::SEARCH)
            );
        }
        Ok(condition)
    }
}
