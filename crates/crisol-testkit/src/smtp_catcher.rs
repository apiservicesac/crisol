use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// A throwaway SMTP server on a free local port that keeps every message it
/// receives (its raw `DATA`), for tests of outgoing mail: nothing leaves
/// the machine. Recipients listed in `refused` get a permanent `550`, and
/// while `failing` is set every `MAIL FROM` gets a temporary `451`.
pub struct SmtpCatcher {
    pub port: u16,
    messages: Arc<Mutex<Vec<String>>>,
    failing: Arc<Mutex<bool>>,
}

impl SmtpCatcher {
    pub const HOST: &'static str = "127.0.0.1";
    pub const REFUSED_RECIPIENT: &'static str = "refused@example.com";

    pub async fn start() -> Self {
        let listener = TcpListener::bind((Self::HOST, 0))
            .await
            .expect("the SMTP catcher binds a port");
        let port = listener.local_addr().expect("a local address").port();
        let messages = Arc::new(Mutex::new(Vec::new()));
        let failing = Arc::new(Mutex::new(false));
        let (kept, failure) = (messages.clone(), failing.clone());
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(Self::serve(stream, kept.clone(), failure.clone()));
            }
        });
        Self {
            port,
            messages,
            failing,
        }
    }

    /// The raw messages received so far.
    pub fn messages(&self) -> Vec<String> {
        self.messages
            .lock()
            .map(|kept| kept.clone())
            .unwrap_or_default()
    }

    /// Answers every new message with a temporary failure, or stops doing so.
    pub fn set_failing(&self, failing: bool) {
        if let Ok(mut flag) = self.failing.lock() {
            *flag = failing;
        }
    }

    async fn serve(
        stream: TcpStream,
        messages: Arc<Mutex<Vec<String>>>,
        failing: Arc<Mutex<bool>>,
    ) -> std::io::Result<()> {
        let (reader, mut writer) = stream.into_split();
        let mut lines = BufReader::new(reader);
        writer.write_all(b"220 catcher ESMTP\r\n").await?;
        let mut line = String::new();
        loop {
            line.clear();
            if lines.read_line(&mut line).await? == 0 {
                return Ok(());
            }
            let command = line.trim_end().to_ascii_uppercase();
            let reply: &[u8] = if command.starts_with("EHLO") {
                b"250-catcher\r\n250 8BITMIME\r\n"
            } else if command.starts_with("MAIL FROM") {
                if failing.lock().map(|flag| *flag).unwrap_or(false) {
                    b"451 4.3.0 Try again later\r\n"
                } else {
                    b"250 OK\r\n"
                }
            } else if command.starts_with("RCPT TO") {
                if command.contains(&Self::REFUSED_RECIPIENT.to_ascii_uppercase()) {
                    b"550 5.1.1 No such user\r\n"
                } else {
                    b"250 OK\r\n"
                }
            } else if command == "DATA" {
                writer.write_all(b"354 Go ahead\r\n").await?;
                let mut data = String::new();
                loop {
                    line.clear();
                    if lines.read_line(&mut line).await? == 0 {
                        return Ok(());
                    }
                    if line == ".\r\n" {
                        break;
                    }
                    data.push_str(&line);
                }
                if let Ok(mut kept) = messages.lock() {
                    kept.push(data);
                }
                b"250 OK queued\r\n"
            } else if command == "QUIT" {
                writer.write_all(b"221 Bye\r\n").await?;
                return Ok(());
            } else {
                b"250 OK\r\n"
            };
            writer.write_all(reply).await?;
        }
    }
}
