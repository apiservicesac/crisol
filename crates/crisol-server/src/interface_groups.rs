use crisol_core::{BaseGroups, ExternalIdentifier};
use crisol_security::UserContextLoader;

use crate::ApiError;
use crate::request_scope::RequestScope;

pub(crate) struct InterfaceGroups;

impl InterfaceGroups {
    pub(crate) async fn ids(scope: &mut RequestScope) -> Result<Vec<i64>, ApiError> {
        let mut group_ids = scope.policy.subject().user.group_ids.clone();
        if !scope.developer_mode {
            let technical_features = Self::technical_features_id(scope).await?;
            group_ids.retain(|group_id| Some(*group_id) != technical_features);
        }
        Ok(group_ids)
    }

    pub(crate) fn xml_ids(scope: &RequestScope) -> Vec<&ExternalIdentifier> {
        scope
            .user
            .group_xml_ids
            .iter()
            .filter(|xml_id| scope.developer_mode || **xml_id != BaseGroups::TECHNICAL_FEATURES)
            .collect()
    }

    async fn technical_features_id(scope: &mut RequestScope) -> Result<Option<i64>, ApiError> {
        Ok(scope
            .environment
            .reference_in(
                UserContextLoader::GROUP_MODEL,
                &BaseGroups::TECHNICAL_FEATURES,
            )
            .await?)
    }
}
