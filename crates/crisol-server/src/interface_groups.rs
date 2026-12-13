use crisol_core::ExternalIdentifier;
use crisol_security::{Capabilities, Capability};

use crate::ApiError;
use crate::request_scope::RequestScope;

pub(crate) struct InterfaceGroups;

impl InterfaceGroups {
    pub(crate) async fn ids(scope: &mut RequestScope) -> Result<Vec<i64>, ApiError> {
        let mut group_ids = scope.policy.subject().user.group_ids.clone();
        if !scope.developer_mode {
            let developer_tools = Self::developer_tools_id(scope).await?;
            group_ids.retain(|group_id| Some(*group_id) != developer_tools);
        }
        Ok(group_ids)
    }

    pub(crate) fn xml_ids(scope: &RequestScope) -> Vec<&ExternalIdentifier> {
        let developer_tools =
            Capabilities::group(scope.environment.registry(), Capability::DeveloperMode);
        scope
            .user
            .group_xml_ids
            .iter()
            .filter(|xml_id| scope.developer_mode || Some(*xml_id) != developer_tools)
            .collect()
    }

    async fn developer_tools_id(scope: &mut RequestScope) -> Result<Option<i64>, ApiError> {
        let registry = scope.environment.registry().clone();
        let Some(group) = Capabilities::group(&registry, Capability::DeveloperMode) else {
            return Ok(None);
        };
        Ok(scope.environment.reference_optional(group).await?)
    }
}
