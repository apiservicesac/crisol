use std::fmt::Write;
use std::path::Path;
use std::process::{ExitStatus, Stdio};

use crisol_orm::{OrmError, PdfDocument};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, Command};

use crate::{PaperMuncherArguments, PipeRequest};

/// One run of Paper Muncher printing one document: the program asks for
/// the body, header and footer over its pipe (HTTP on its standard output,
/// answered on its standard input), gets nothing else, and sends the PDF
/// back with a `PUT`. When the pipe fails its ends are closed, which ends
/// the program; dropping the print kills it.
pub(crate) struct PaperMuncherSession<'a> {
    document: &'a PdfDocument,
    max_pdf_bytes: usize,
}

impl<'a> PaperMuncherSession<'a> {
    /// What the program's error output keeps for the error message.
    pub(crate) const MAX_ERROR_BYTES: usize = 4096;
    pub(crate) const HTML_TYPE: &'static str = "text/html; charset=utf-8";

    pub(crate) fn new(document: &'a PdfDocument, max_pdf_bytes: usize) -> Self {
        Self {
            document,
            max_pdf_bytes,
        }
    }

    pub(crate) async fn print(&self, binary: &Path) -> Result<Vec<u8>, OrmError> {
        let mut child = Command::new(binary)
            .args(PaperMuncherArguments::of(self.document))
            .env_clear()
            .env("NO_COLOR", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| {
                OrmError::Pdf(format!(
                    "cannot run Paper Muncher at {}: {error}",
                    binary.display()
                ))
            })?;
        let (Some(input), Some(output), Some(errors)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(OrmError::Pdf(
                "Paper Muncher's pipes are not open".to_owned(),
            ));
        };
        let (served, errors) = tokio::join!(
            self.serve(input, BufReader::new(output)),
            Self::error_output(errors)
        );
        let status = child
            .wait()
            .await
            .map_err(|error| OrmError::Pdf(format!("Paper Muncher did not finish: {error}")))?;
        match (served, status.success()) {
            (Err(error), _) => Err(error),
            (Ok(Some(pdf)), true) => Ok(pdf),
            (Ok(None), true) => Err(OrmError::Pdf("Paper Muncher printed no PDF".to_owned())),
            (Ok(_), false) => Err(Self::failure(status, &errors)),
        }
    }

    /// Answers the program's requests until it closes its output; the PDF
    /// it sent, if any.
    async fn serve<Output: AsyncRead + Unpin>(
        &self,
        input: ChildStdin,
        mut output: BufReader<Output>,
    ) -> Result<Option<Vec<u8>>, OrmError> {
        let mut input = Some(input);
        let mut pdf = None;
        while let Some(request) = PipeRequest::read(&mut output, self.max_pdf_bytes).await? {
            let Some(writer) = input.as_mut() else {
                return Err(OrmError::Pdf(
                    "Paper Muncher asked for more after the PDF".to_owned(),
                ));
            };
            match (request.method.as_str(), request.target.as_str()) {
                ("PUT", PaperMuncherArguments::OUTPUT) if request.body.starts_with(b"%PDF") => {
                    Self::respond(writer, "200 OK", "", b"").await?;
                    pdf = Some(request.body);
                    input = None;
                }
                ("GET", target) => match self.page(target) {
                    Some(html) => {
                        Self::respond(writer, "200 OK", Self::HTML_TYPE, html.as_bytes()).await?
                    }
                    None => Self::respond(writer, "404 Not Found", "", b"").await?,
                },
                _ => Self::respond(writer, "400 Bad Request", "", b"").await?,
            }
        }
        Ok(pdf)
    }

    /// The pages of the document; nothing else is served.
    fn page(&self, target: &str) -> Option<&str> {
        match target {
            PaperMuncherArguments::BODY => Some(&self.document.body),
            PaperMuncherArguments::HEADER => self.document.header.as_deref(),
            PaperMuncherArguments::FOOTER => self.document.footer.as_deref(),
            _ => None,
        }
    }

    async fn respond(
        writer: &mut ChildStdin,
        status: &str,
        content_type: &str,
        body: &[u8],
    ) -> Result<(), OrmError> {
        let mut response = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\n", body.len());
        if !content_type.is_empty() {
            let _ = writeln!(response, "Content-Type: {content_type}\r");
        }
        response.push_str("\r\n");
        let mut bytes = response.into_bytes();
        bytes.extend_from_slice(body);
        writer
            .write_all(&bytes)
            .await
            .and(writer.flush().await)
            .map_err(|error| OrmError::Pdf(format!("cannot answer Paper Muncher: {error}")))
    }

    /// The first bytes of the program's error output, reading it all so the
    /// program never waits on it.
    async fn error_output<Errors: AsyncRead + Unpin>(mut errors: Errors) -> String {
        let mut kept = Vec::new();
        let mut chunk = [0; 1024];
        while let Ok(read) = errors.read(&mut chunk).await
            && read > 0
        {
            let room = Self::MAX_ERROR_BYTES.saturating_sub(kept.len());
            kept.extend_from_slice(&chunk[..read.min(room)]);
        }
        String::from_utf8_lossy(&kept).trim().to_owned()
    }

    fn failure(status: ExitStatus, errors: &str) -> OrmError {
        OrmError::Pdf(match errors.is_empty() {
            true => format!("Paper Muncher failed ({status})"),
            false => format!("Paper Muncher failed ({status}): {errors}"),
        })
    }
}
