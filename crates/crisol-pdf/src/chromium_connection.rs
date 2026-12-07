use chromiumoxide::Browser;
use futures::StreamExt;
use tokio::task::JoinHandle;

use crate::TlsProvider;

/// A DevTools connection to Chromium and the task that reads its messages.
pub struct ChromiumConnection {
    pub browser: Browser,
    reader: JoinHandle<()>,
}

impl ChromiumConnection {
    /// Connects to `http://host:port` (or a `ws://` DevTools address).
    pub async fn open(endpoint: &str) -> Result<Self, chromiumoxide::error::CdpError> {
        TlsProvider::ensure_installed();
        let (browser, mut handler) = Browser::connect(endpoint).await?;
        let reader = tokio::spawn(async move {
            while let Some(event) = handler.next().await {
                if let Err(error) = event {
                    tracing::debug!(%error, "Chromium connection message");
                }
            }
        });
        Ok(Self { browser, reader })
    }

    /// Whether the connection still reads Chromium's messages.
    pub fn is_open(&self) -> bool {
        !self.reader.is_finished()
    }
}

impl Drop for ChromiumConnection {
    fn drop(&mut self) {
        self.reader.abort();
    }
}
