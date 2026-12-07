/// Why an `HttpRequest` got no answer: a wrong URL, a server that cannot
/// be reached or answered garbage. `temporary` failures (the connection,
/// a timeout) are worth trying again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpFailure {
    pub reason: String,
    pub temporary: bool,
}

impl HttpFailure {
    pub fn permanent(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            temporary: false,
        }
    }

    pub fn temporary(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            temporary: true,
        }
    }
}

impl std::fmt::Display for HttpFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.reason)
    }
}
