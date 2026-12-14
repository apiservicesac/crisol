use std::sync::{Arc, OnceLock};
use std::time::Duration;

use crisol_hooks::{BusBackends, BusProtocol, BusRecord};
use sqlx::postgres::PgListener;
use tokio::sync::broadcast;

use crate::ServerState;

pub(crate) struct BusHub {
    state: ServerState,
    sender: broadcast::Sender<Arc<BusRecord>>,
    listening: OnceLock<()>,
}

impl BusHub {
    const CAPACITY: usize = 1024;
    const RETRY: Duration = Duration::from_secs(5);
    const POLL: Duration = Duration::from_secs(2);
    const BATCH: i64 = 500;
    pub(crate) const MISSED_LIMIT: i64 = 200;

    pub(crate) fn new(state: ServerState) -> Arc<Self> {
        let (sender, _) = broadcast::channel(Self::CAPACITY);
        Arc::new(Self {
            state,
            sender,
            listening: OnceLock::new(),
        })
    }

    pub(crate) fn subscribe(self: &Arc<Self>) -> broadcast::Receiver<Arc<BusRecord>> {
        if self.listening.set(()).is_ok() {
            let hub = self.clone();
            tokio::spawn(async move { hub.listen().await });
        }
        self.sender.subscribe()
    }

    pub(crate) async fn personal_channels(&self, user_id: i64) -> Vec<String> {
        let Some(backend) = BusBackends::of(&self.state.registry.current()) else {
            return Vec::new();
        };
        let Ok(mut environment) = self.state.begin_environment().await else {
            return Vec::new();
        };
        let channels = backend
            .personal_channels(&mut environment, user_id)
            .await
            .unwrap_or_default();
        let _ = environment.rollback().await;
        channels
    }

    pub(crate) async fn missed(&self, channels: &[String], after: i64) -> Vec<BusRecord> {
        if channels.is_empty() {
            return Vec::new();
        }
        self.records_after(after, Some(channels), Self::MISSED_LIMIT)
            .await
    }

    async fn records_after(
        &self,
        after: i64,
        channels: Option<&[String]>,
        limit: i64,
    ) -> Vec<BusRecord> {
        let Some(backend) = BusBackends::of(&self.state.registry.current()) else {
            return Vec::new();
        };
        let Ok(mut environment) = self.state.begin_environment().await else {
            return Vec::new();
        };
        let records = backend
            .records_after(&mut environment, after, channels, limit)
            .await
            .unwrap_or_default();
        let _ = environment.rollback().await;
        records
    }

    async fn last_id(&self) -> i64 {
        let Some(backend) = BusBackends::of(&self.state.registry.current()) else {
            return 0;
        };
        let Ok(mut environment) = self.state.begin_environment().await else {
            return 0;
        };
        let last = backend.last_id(&mut environment).await.unwrap_or_default();
        let _ = environment.rollback().await;
        last
    }

    async fn listen(self: Arc<Self>) {
        if BusBackends::of(&self.state.registry.current()).is_none() {
            return;
        }
        let mut last = self.last_id().await;
        loop {
            if let Err(error) = self.relay(&mut last).await {
                tracing::warn!(%error, "the bus listener stopped; retrying");
                tokio::time::sleep(Self::RETRY).await;
            }
        }
    }

    async fn relay(&self, last: &mut i64) -> Result<(), sqlx::Error> {
        let mut listener = PgListener::connect_with(&self.state.pool).await?;
        listener.listen(BusProtocol::NOTIFY_CHANNEL).await?;
        loop {
            if let Ok(received) = tokio::time::timeout(Self::POLL, listener.recv()).await {
                received?;
            }
            for record in self.records_after(*last, None, Self::BATCH).await {
                *last = (*last).max(record.id);
                let _ = self.sender.send(Arc::new(record));
            }
        }
    }
}
