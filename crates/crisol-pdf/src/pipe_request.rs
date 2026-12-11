use crisol_orm::OrmError;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};

/// One HTTP request Paper Muncher writes on its standard output, where its
/// `pipe:` addresses are served: a `GET` of a document or the `PUT` of
/// the printed PDF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeRequest {
    pub method: String,
    pub target: String,
    pub body: Vec<u8>,
}

impl PipeRequest {
    /// Longest request line and headers.
    pub(crate) const MAX_HEAD_BYTES: usize = 64 * 1024;
    pub(crate) const MAX_HEADERS: usize = 32;
    pub(crate) const HEAD_END: &'static [u8] = b"\r\n\r\n";
    pub(crate) const CONTENT_LENGTH: &'static str = "content-length";

    /// The next request, `None` once the program closed its output; a body
    /// longer than `max_body_bytes` is refused.
    pub async fn read<Reader: AsyncBufRead + Unpin>(
        reader: &mut Reader,
        max_body_bytes: usize,
    ) -> Result<Option<Self>, OrmError> {
        let mut head = Vec::new();
        while !head.ends_with(Self::HEAD_END) {
            if head.len() > Self::MAX_HEAD_BYTES {
                return Err(Self::failure("a request head is too long"));
            }
            let read = reader
                .read_until(b'\n', &mut head)
                .await
                .map_err(|error| Self::failure(&error.to_string()))?;
            if read == 0 {
                return match head.iter().all(u8::is_ascii_whitespace) {
                    true => Ok(None),
                    false => Err(Self::failure("the request ended early")),
                };
            }
        }
        let mut headers = [httparse::EMPTY_HEADER; Self::MAX_HEADERS];
        let mut parsed = httparse::Request::new(&mut headers);
        match parsed.parse(&head) {
            Ok(httparse::Status::Complete(_)) => {}
            _ => return Err(Self::failure("an unreadable request")),
        }
        let length = parsed
            .headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(Self::CONTENT_LENGTH))
            .map(|header| {
                std::str::from_utf8(header.value)
                    .ok()
                    .and_then(|value| value.trim().parse::<usize>().ok())
                    .ok_or_else(|| Self::failure("an invalid Content-Length"))
            })
            .transpose()?
            .unwrap_or(0);
        if length > max_body_bytes {
            return Err(OrmError::Pdf(format!(
                "the PDF is larger than {max_body_bytes} bytes"
            )));
        }
        let mut body = vec![0; length];
        reader
            .read_exact(&mut body)
            .await
            .map_err(|error| Self::failure(&error.to_string()))?;
        Ok(Some(Self {
            method: parsed.method.unwrap_or_default().to_owned(),
            target: parsed.path.unwrap_or_default().to_owned(),
            body,
        }))
    }

    fn failure(reason: &str) -> OrmError {
        OrmError::Pdf(format!("Paper Muncher's pipe: {reason}"))
    }
}
