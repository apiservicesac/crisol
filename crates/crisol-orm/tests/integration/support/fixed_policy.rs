use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::BoxFuture;
use crisol_orm::sql::{SqlFragment, SqlParameters};
use crisol_orm::{AccessPolicy, AccessRule, Environment, FieldAccess, FieldAccessLevel, OrmError};

/// A policy with fixed answers: partners of one city may be read, nothing
/// may be created, `city` is read-only and `active` hidden.
pub(crate) struct FixedPolicy {
    pub city: String,
}

impl FixedPolicy {
    fn city_predicate(&self) -> SqlFragment {
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_text(&self.city);
        SqlFragment::new(
            format!("{}.\"city\" = {placeholder}", SqlFragment::ALIAS),
            parameters,
        )
    }
}

impl AccessPolicy for FixedPolicy {
    fn user_id(&self) -> i64 {
        7
    }

    fn rule<'a>(
        &'a self,
        _environment: &'a mut Environment,
        model: &'a str,
        operation: &'a str,
    ) -> BoxFuture<'a, Result<Arc<AccessRule>, OrmError>> {
        Box::pin(async move {
            let rule = match (model, operation) {
                (_, "create") => AccessRule::denied(model, operation),
                ("res.partner", _) => AccessRule {
                    predicate: Some(self.city_predicate()),
                    ..AccessRule::unrestricted(model, operation)
                },
                _ => AccessRule::unrestricted(model, operation),
            };
            Ok(Arc::new(rule))
        })
    }

    fn field_access<'a>(
        &'a self,
        _environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<Arc<FieldAccess>, OrmError>> {
        Box::pin(async move {
            let levels = HashMap::from([
                ("city".to_owned(), FieldAccessLevel::ReadOnly),
                ("active".to_owned(), FieldAccessLevel::Hidden),
            ]);
            Ok(Arc::new(if model == "res.partner" {
                FieldAccess::new(model, levels)
            } else {
                FieldAccess::unrestricted(model)
            }))
        })
    }

    fn records_changed<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }
}
