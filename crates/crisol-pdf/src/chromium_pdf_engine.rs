use std::sync::Arc;
use std::time::Duration;

use chromiumoxide::cdp::browser_protocol::emulation::SetScriptExecutionDisabledParams;
use chromiumoxide::cdp::browser_protocol::network::{
    BlockPattern, EnableParams, SetBlockedUrLsParams,
};
use chromiumoxide::cdp::browser_protocol::target::{
    CreateBrowserContextParams, CreateTargetParams,
};
use crisol_orm::{OrmError, PdfDocument, PdfEngine, PdfFuture};
use tokio::sync::Mutex;

use crate::{ChromiumConnection, ChromiumPrintSettings};

/// Prints documents with a headless Chromium reached over the DevTools
/// protocol (the `crisol-pdf` service). Each document gets its own browser
/// context, without JavaScript and without network: everything it shows
/// is inside its HTML. The connection is opened on first use and opened
/// again when it is lost.
pub struct ChromiumPdfEngine {
    endpoint: String,
    timeout: Duration,
    connection: Mutex<Option<Arc<ChromiumConnection>>>,
}

impl ChromiumPdfEngine {
    pub const NAME: &'static str = "chromium";
    /// Longest print of one document.
    pub const TIMEOUT: Duration = Duration::from_secs(120);
    /// Every address a document could load from.
    pub const BLOCKED_PATTERNS: [&'static str; 6] = [
        "http://*:*/*",
        "https://*:*/*",
        "ws://*:*/*",
        "wss://*:*/*",
        "ftp://*:*/*",
        "file:///*",
    ];

    /// `endpoint` is the DevTools address: `http://crisol-pdf:9222`.
    pub fn new(endpoint: &str) -> Self {
        Self {
            endpoint: endpoint.to_owned(),
            timeout: Self::TIMEOUT,
            connection: Mutex::new(None),
        }
    }

    async fn connection(&self) -> Result<Arc<ChromiumConnection>, OrmError> {
        let mut connection = self.connection.lock().await;
        if let Some(open) = connection.as_ref().filter(|open| open.is_open()) {
            return Ok(open.clone());
        }
        let opened = Arc::new(
            ChromiumConnection::open(&self.endpoint)
                .await
                .map_err(|error| {
                    OrmError::Pdf(format!(
                        "cannot reach the PDF engine at {}: {error}",
                        self.endpoint
                    ))
                })?,
        );
        *connection = Some(opened.clone());
        Ok(opened)
    }

    async fn forget(&self) {
        *self.connection.lock().await = None;
    }

    async fn print(
        connection: &ChromiumConnection,
        document: &PdfDocument,
    ) -> Result<Vec<u8>, chromiumoxide::error::CdpError> {
        let browser = &connection.browser;
        let context_id = browser
            .create_browser_context(CreateBrowserContextParams::default())
            .await?;
        let target = CreateTargetParams::builder()
            .url("about:blank")
            .browser_context_id(context_id.clone())
            .build()
            .map_err(chromiumoxide::error::CdpError::msg)?;
        let printed = async {
            let page = browser.new_page(target).await?;
            page.execute(SetScriptExecutionDisabledParams::new(true))
                .await?;
            page.execute(EnableParams::default()).await?;
            page.execute(
                SetBlockedUrLsParams::builder()
                    .url_patterns(
                        Self::BLOCKED_PATTERNS
                            .iter()
                            .map(|pattern| BlockPattern::new(*pattern, true)),
                    )
                    .build(),
            )
            .await?;
            page.set_content(&document.body).await?;
            let pdf = page.pdf(ChromiumPrintSettings::params(document)).await;
            page.close().await?;
            pdf
        }
        .await;
        browser.dispose_browser_context(context_id).await?;
        printed
    }
}

impl PdfEngine for ChromiumPdfEngine {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn render<'a>(&'a self, document: &'a PdfDocument) -> PdfFuture<'a, Vec<u8>> {
        Box::pin(async move {
            let connection = self.connection().await?;
            match tokio::time::timeout(self.timeout, Self::print(&connection, document)).await {
                Ok(Ok(pdf)) => Ok(pdf),
                Ok(Err(error)) => {
                    self.forget().await;
                    Err(OrmError::Pdf(format!("the PDF engine failed: {error}")))
                }
                Err(_) => {
                    self.forget().await;
                    Err(OrmError::Pdf(format!(
                        "the PDF engine took more than {} seconds",
                        self.timeout.as_secs()
                    )))
                }
            }
        })
    }
}
