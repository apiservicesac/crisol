use super::HttpFailure;

/// Joins the chunks of a body sent with `Transfer-Encoding: chunked`.
pub struct ChunkedBody;

impl ChunkedBody {
    pub fn decode(encoded: &[u8]) -> Result<Vec<u8>, HttpFailure> {
        let mut body = Vec::new();
        let mut rest = encoded;
        loop {
            let line_end = Self::line_end(rest)?;
            let size_text = String::from_utf8_lossy(&rest[..line_end]);
            let size_text = size_text.split(';').next().unwrap_or_default().trim();
            let size = usize::from_str_radix(size_text, 16)
                .map_err(|_| HttpFailure::permanent("malformed chunked body"))?;
            rest = &rest[line_end + 2..];
            if size == 0 {
                return Ok(body);
            }
            if rest.len() < size + 2 {
                return Err(HttpFailure::permanent("truncated chunked body"));
            }
            body.extend_from_slice(&rest[..size]);
            rest = &rest[size + 2..];
        }
    }

    fn line_end(bytes: &[u8]) -> Result<usize, HttpFailure> {
        bytes
            .windows(2)
            .position(|pair| pair == b"\r\n")
            .ok_or_else(|| HttpFailure::permanent("truncated chunked body"))
    }
}
