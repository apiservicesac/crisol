use std::collections::BTreeSet;
use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket};
use crisol_hooks::{BusChannel, BusRecord};
use crisol_security::{PermissionPolicy, UserContext};
use serde_json::{Value as Json, json};
use tokio::sync::broadcast::error::RecvError;

use super::BusHub;
use crate::ServerState;

pub(crate) struct BusSocket {
    state: ServerState,
    hub: Arc<BusHub>,
    user: Arc<UserContext>,
    policy: Arc<PermissionPolicy>,
    own: BTreeSet<String>,
    channels: BTreeSet<String>,
}

impl BusSocket {
    const MAX_CHANNELS: usize = 100;

    pub(crate) fn new(
        state: ServerState,
        hub: Arc<BusHub>,
        user: Arc<UserContext>,
        policy: Arc<PermissionPolicy>,
        personal: Vec<String>,
    ) -> Self {
        let own: BTreeSet<String> = personal.into_iter().collect();
        Self {
            state,
            hub,
            user,
            policy,
            channels: own.clone(),
            own,
        }
    }

    pub(crate) async fn run(mut self, mut socket: WebSocket) {
        let mut events = self.hub.subscribe();
        loop {
            tokio::select! {
                incoming = socket.recv() => {
                    let Some(Ok(message)) = incoming else { return };
                    let Message::Text(text) = message else { continue };
                    let Ok(request) = serde_json::from_str::<Json>(text.as_str()) else { continue };
                    if request.get("event").and_then(Json::as_str) != Some("subscribe") {
                        continue;
                    }
                    self.subscribe(&request).await;
                    let after = request.get("last").and_then(Json::as_i64).unwrap_or(i64::MAX);
                    let channels: Vec<String> = self.channels.iter().cloned().collect();
                    for event in self.hub.missed(&channels, after).await {
                        if socket.send(Message::Text(Self::encoded(&event).into())).await.is_err() {
                            return;
                        }
                    }
                    let answer = json!({ "type": "bus/subscribed", "channels": channels });
                    if socket.send(Message::Text(answer.to_string().into())).await.is_err() {
                        return;
                    }
                }
                event = events.recv() => {
                    match event {
                        Ok(event) if self.channels.contains(&event.channel) => {
                            if socket.send(Message::Text(Self::encoded(&event).into())).await.is_err() {
                                return;
                            }
                        }
                        Ok(_) | Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => return,
                    }
                }
            }
        }
    }

    fn encoded(record: &BusRecord) -> String {
        json!({
            "id": record.id,
            "channel": record.channel,
            "type": record.message.get("type").cloned().unwrap_or(Json::Null),
            "payload": record.message.get("payload").cloned().unwrap_or(Json::Null),
        })
        .to_string()
    }

    async fn subscribe(&mut self, request: &Json) {
        let requested: Vec<String> = request
            .get("channels")
            .and_then(Json::as_array)
            .map(|channels| {
                channels
                    .iter()
                    .filter_map(Json::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let mut allowed = self.own.clone();
        for channel in requested.into_iter().take(Self::MAX_CHANNELS) {
            if allowed.contains(&channel) || self.readable(&channel).await {
                allowed.insert(channel);
            }
        }
        self.channels = allowed;
    }

    async fn readable(&self, channel: &str) -> bool {
        let Some((model, id)) = BusChannel::parse_record(channel) else {
            return false;
        };
        let Ok(environment) = self.state.begin_environment().await else {
            return false;
        };
        let mut environment = self.user.enter(environment, self.policy.clone());
        if environment.registry().model(&model).is_err() {
            return false;
        }
        let readable = environment
            .browse(&model, vec![id])
            .read(&mut environment, &["id"])
            .await
            .is_ok_and(|rows| rows.len() == 1);
        let _ = environment.rollback().await;
        readable
    }
}
