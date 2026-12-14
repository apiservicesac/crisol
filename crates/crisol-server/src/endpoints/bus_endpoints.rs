use std::sync::Arc;

use axum::Extension;
use axum::extract::State;
use axum::extract::ws::WebSocketUpgrade;
use axum::response::Response;

use crate::bus::{BusHub, BusSocket};
use crate::request_scope::RequestScope;
use crate::{ApiError, ServerState};

pub(crate) struct BusEndpoints;

impl BusEndpoints {
    pub(crate) async fn websocket(
        State(state): State<ServerState>,
        Extension(hub): Extension<Arc<BusHub>>,
        scope: RequestScope,
        upgrade: WebSocketUpgrade,
    ) -> Result<Response, ApiError> {
        let user = scope.user.clone();
        let policy = scope.policy.clone();
        scope.commit().await?;
        let personal = hub.personal_channels(user.user_id).await;
        Ok(upgrade.on_upgrade(move |socket| {
            BusSocket::new(state, hub, user, policy, personal).run(socket)
        }))
    }
}
