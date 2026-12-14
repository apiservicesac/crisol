use std::sync::Arc;
use std::time::Duration;

use rustls::ClientConfig;
use rustls::pki_types::ServerName;
use tokio::io::{
    AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader, ReadHalf,
    WriteHalf,
};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

use super::{ImapResponse, ImapSettings};
use crate::{DeliveryFailure, EgressPolicy};

trait ImapStream: AsyncRead + AsyncWrite + Unpin + Send {}

impl<T: AsyncRead + AsyncWrite + Unpin + Send> ImapStream for T {}

pub struct ImapSession {
    reader: BufReader<ReadHalf<Box<dyn ImapStream>>>,
    writer: WriteHalf<Box<dyn ImapStream>>,
    next_tag: u32,
    host: String,
}

impl ImapSession {
    const TIMEOUT: Duration = Duration::from_secs(60);
    const MAX_LINE: usize = 64 * 1024;
    const MAX_LITERAL: usize = 50 * 1024 * 1024;

    pub async fn open(settings: &ImapSettings) -> Result<Self, DeliveryFailure> {
        let address = EgressPolicy::process()
            .resolve(&settings.host, settings.port)
            .await?
            .first()
            .copied()
            .ok_or_else(|| {
                DeliveryFailure::temporary(format!("cannot resolve {}", settings.host))
            })?;
        let tcp = tokio::time::timeout(Self::TIMEOUT, TcpStream::connect(address))
            .await
            .map_err(|_| Self::late(&settings.host))?
            .map_err(|error| DeliveryFailure::temporary(error.to_string()))?;
        let stream: Box<dyn ImapStream> = if settings.ssl {
            let name = ServerName::try_from(settings.host.clone())
                .map_err(|error| DeliveryFailure::permanent(error.to_string()))?;
            let tls = TlsConnector::from(Arc::new(Self::tls()))
                .connect(name, tcp)
                .await
                .map_err(|error| DeliveryFailure::temporary(error.to_string()))?;
            Box::new(tls)
        } else {
            Box::new(tcp)
        };
        let (reader, writer) = tokio::io::split(stream);
        let mut session = Self {
            reader: BufReader::new(reader),
            writer,
            next_tag: 1,
            host: settings.host.clone(),
        };
        let greeting = session.read_line().await?;
        if !(greeting.starts_with("* OK") || greeting.starts_with("* PREAUTH")) {
            return Err(DeliveryFailure::temporary(format!(
                "{} refused the connection: {greeting}",
                settings.host
            )));
        }
        session
            .command(&format!(
                "LOGIN {} {}",
                Self::quoted(&settings.user)?,
                Self::quoted(&settings.password)?
            ))
            .await
            .map_err(|failure| DeliveryFailure::permanent(failure.reason))?;
        Ok(session)
    }

    pub async fn command(&mut self, command: &str) -> Result<ImapResponse, DeliveryFailure> {
        let tag = format!("C{}", self.next_tag);
        self.next_tag += 1;
        tokio::time::timeout(
            Self::TIMEOUT,
            self.writer
                .write_all(format!("{tag} {command}\r\n").as_bytes()),
        )
        .await
        .map_err(|_| Self::late(&self.host))?
        .map_err(|error| DeliveryFailure::temporary(error.to_string()))?;
        let mut response = ImapResponse::default();
        loop {
            let line = self.read_line().await?;
            if let Some(status) = line.strip_prefix(&format!("{tag} ")) {
                return if status.starts_with("OK") {
                    Ok(response)
                } else {
                    Err(DeliveryFailure::temporary(format!(
                        "{}: {status}",
                        self.host
                    )))
                };
            }
            let mut full = line;
            while let Some(size) = Self::literal_size(&full) {
                if size > Self::MAX_LITERAL {
                    return Err(DeliveryFailure::permanent(format!(
                        "{} sent a message larger than allowed",
                        self.host
                    )));
                }
                let mut literal = vec![0; size];
                tokio::time::timeout(Self::TIMEOUT, self.reader.read_exact(&mut literal))
                    .await
                    .map_err(|_| Self::late(&self.host))?
                    .map_err(|error| DeliveryFailure::temporary(error.to_string()))?;
                response.literals.push(literal);
                full = self.read_line().await?;
            }
            response.untagged.push(full);
        }
    }

    pub async fn logout(mut self) -> Result<(), DeliveryFailure> {
        self.command("LOGOUT").await.map(|_| ())
    }

    async fn read_line(&mut self) -> Result<String, DeliveryFailure> {
        let mut line = Vec::new();
        let read = tokio::time::timeout(
            Self::TIMEOUT,
            (&mut self.reader)
                .take(Self::MAX_LINE as u64)
                .read_until(b'\n', &mut line),
        )
        .await
        .map_err(|_| Self::late(&self.host))?
        .map_err(|error| DeliveryFailure::temporary(error.to_string()))?;
        if read == 0 {
            return Err(DeliveryFailure::temporary(format!(
                "{} closed the connection",
                self.host
            )));
        }
        if !line.ends_with(b"\n") {
            return Err(DeliveryFailure::permanent(format!(
                "{} sent a line too long",
                self.host
            )));
        }
        Ok(String::from_utf8_lossy(&line)
            .trim_end_matches(['\r', '\n'])
            .to_owned())
    }

    fn literal_size(line: &str) -> Option<usize> {
        let open = line.strip_suffix('}')?.rfind('{')?;
        line[open + 1..line.len() - 1].parse().ok()
    }

    fn quoted(text: &str) -> Result<String, DeliveryFailure> {
        if text.contains(['\r', '\n', '\0']) {
            return Err(DeliveryFailure::permanent(
                "The credentials contain line breaks.",
            ));
        }
        Ok(format!(
            "\"{}\"",
            text.replace('\\', "\\\\").replace('"', "\\\"")
        ))
    }

    fn late(host: &str) -> DeliveryFailure {
        DeliveryFailure::temporary(format!("{host} did not answer in time"))
    }

    fn tls() -> ClientConfig {
        let roots = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth()
    }
}
