use std::sync::{Arc, Mutex};

use crisol_module_base::services::EgressPolicy;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// A throwaway SMS gateway on a local port: answers every request with the
/// next status of `statuses` (the last one repeats) and keeps the requests
/// it received. Tests never reach a real gateway.
pub struct GatewayCatcher {
    pub url: String,
    requests: Arc<Mutex<Vec<String>>>,
}

impl GatewayCatcher {
    pub async fn start(statuses: &[u16]) -> Self {
        EgressPolicy::allow_private_networks();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/send", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let received = requests.clone();
        let statuses = statuses.to_vec();
        tokio::spawn(async move {
            let mut served = 0usize;
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    return;
                };
                let request = Self::read_request(&mut socket).await;
                received.lock().unwrap().push(request);
                let status = statuses[served.min(statuses.len() - 1)];
                served += 1;
                let body = if status < 300 {
                    "{\"ok\":true}"
                } else {
                    "refused"
                };
                let answer = format!(
                    "HTTP/1.1 {status} Status\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(answer.as_bytes()).await;
                let _ = socket.shutdown().await;
            }
        });
        Self { url, requests }
    }

    async fn read_request(socket: &mut tokio::net::TcpStream) -> String {
        let mut received = Vec::new();
        let mut buffer = [0u8; 4096];
        while let Ok(read) = socket.read(&mut buffer).await {
            received.extend_from_slice(&buffer[..read]);
            let text = String::from_utf8_lossy(&received).to_string();
            if let Some(end) = text.find("\r\n\r\n") {
                let length: usize = text
                    .lines()
                    .find_map(|line| line.strip_prefix("Content-Length: "))
                    .and_then(|length| length.trim().parse().ok())
                    .unwrap_or(0);
                if received.len() >= end + 4 + length {
                    break;
                }
            }
            if read == 0 {
                break;
            }
        }
        String::from_utf8_lossy(&received).to_string()
    }

    pub fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }

    /// The bodies of the requests received, as JSON.
    pub fn bodies(&self) -> Vec<serde_json::Value> {
        self.requests()
            .iter()
            .filter_map(|request| request.split_once("\r\n\r\n"))
            .filter_map(|(_, body)| serde_json::from_str(body).ok())
            .collect()
    }
}
