use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;

/// What one API request cost, answered as `Server-Timing` so the browser's developer tools show it.
#[derive(Debug)]
pub(crate) struct RequestTiming {
    started: Instant,
    statements: AtomicU64,
}

impl RequestTiming {
    pub(crate) const HEADER: &'static str = "server-timing";

    pub(crate) async fn measure(mut request: Request, next: Next) -> Response {
        let timing = Arc::new(Self {
            started: Instant::now(),
            statements: AtomicU64::new(0),
        });
        request.extensions_mut().insert(timing.clone());
        let mut response = next.run(request).await;
        if let Ok(value) = HeaderValue::from_str(&timing.describe()) {
            response.headers_mut().insert(Self::HEADER, value);
        }
        response
    }

    pub(crate) fn record(&self, statements: u64) {
        self.statements.fetch_add(statements, Ordering::Relaxed);
    }

    fn describe(&self) -> String {
        let milliseconds = self.started.elapsed().as_secs_f64() * 1000.0;
        match self.statements.load(Ordering::Relaxed) {
            0 => format!("app;dur={milliseconds:.1}"),
            statements => {
                format!("app;dur={milliseconds:.1}, sql;desc=\"{statements} statements\"")
            }
        }
    }
}
