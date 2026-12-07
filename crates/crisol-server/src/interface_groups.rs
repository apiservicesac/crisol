use crisol_core::{Domain, DomainOperator, Value};
use crisol_orm::SearchOptions;
use serde_json::json;

use crate::ApiError;
use crate::request_scope::RequestScope;

/// The groups that decide which menus and view elements a request shows:
/// the user's groups, where Technical Features (`base.group_no_one`) only
/// counts in developer mode. Every internal user has that group through
/// Internal User, as in Odoo, so developer mode (`X-Crisol-Debug: 1`)
/// reveals what it reserves to internal users and to nobody else.
pub(crate) struct InterfaceGroups;

impl InterfaceGroups {
    pub(crate) const TECHNICAL_FEATURES_MODULE: &'static str = "base";
    pub(crate) const TECHNICAL_FEATURES_NAME: &'static str = "group_no_one";
    pub(crate) const TECHNICAL_FEATURES: &'static str = "base.group_no_one";
    pub(crate) const GROUP_MODEL: &'static str = "res.groups";
    pub(crate) const IDENTIFIER_MODEL: &'static str = "ir.model.data";

    /// Ids of the groups menus are filtered with.
    pub(crate) async fn ids(scope: &mut RequestScope) -> Result<Vec<i64>, ApiError> {
        let mut group_ids = scope.policy.subject().group_ids.clone();
        if !scope.developer_mode {
            let technical_features = Self::technical_features_id(scope).await?;
            group_ids.retain(|group_id| Some(*group_id) != technical_features);
        }
        Ok(group_ids)
    }

    /// External identifiers of the groups `groups="..."` attributes of views
    /// are checked against.
    pub(crate) fn xml_ids(scope: &RequestScope) -> Vec<&str> {
        scope
            .user
            .group_xml_ids
            .iter()
            .map(String::as_str)
            .filter(|xml_id| scope.developer_mode || *xml_id != Self::TECHNICAL_FEATURES)
            .collect()
    }

    /// The id of Technical Features, read as the superuser.
    async fn technical_features_id(scope: &mut RequestScope) -> Result<Option<i64>, ApiError> {
        let domain = Domain::condition(
            "module",
            DomainOperator::Equal,
            json!(Self::TECHNICAL_FEATURES_MODULE),
        )
        .and(Domain::condition(
            "name",
            DomainOperator::Equal,
            json!(Self::TECHNICAL_FEATURES_NAME),
        ))
        .and(Domain::condition(
            "model",
            DomainOperator::Equal,
            json!(Self::GROUP_MODEL),
        ));
        let rows = scope
            .environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::IDENTIFIER_MODEL,
                        &domain,
                        &["res_id"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await;
        Ok(rows?
            .first()
            .and_then(|row| row.get("res_id"))
            .and_then(Value::as_integer))
    }
}
