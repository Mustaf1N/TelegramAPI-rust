use crate::dispatcher::Dispatcher;
use crate::error::{BotError, BotResult};
use crate::types::Update;
use std::collections::HashMap;
use std::net::SocketAddr;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

#[derive(Debug, Clone)]
pub struct WebhookConfig {
    pub addr: SocketAddr,
    pub path: String,
    pub secret_token: Option<String>,
}

impl WebhookConfig {
    pub fn new(addr: SocketAddr, path: impl Into<String>) -> Self {
        Self {
            addr,
            path: path.into(),
            secret_token: None,
        }
    }

    pub fn with_secret(mut self, token: impl Into<String>) -> Self {
        self.secret_token = Some(token.into());
        self
    }
}

pub async fn serve_webhook(dispatcher: Dispatcher, config: WebhookConfig) -> BotResult<()> {
    let dispatcher = std::sync::Arc::new(dispatcher);
    let config = std::sync::Arc::new(config);
    let listener = TcpListener::bind(config.addr).await.map_err(BotError::Io)?;
    tracing::info!(addr = %config.addr, path = %config.path, "webhook server listening");
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("shutdown signal received, stopping webhook server");
                break;
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, _peer)) => {
                        let dispatcher = dispatcher.clone();
                        let config = config.clone();
                        tokio::spawn(async move {
                            if let Err(error) = handle_connection(stream, &dispatcher, &config).await {
                                tracing::warn!(error = %error, "webhook connection failed");
                            }
                        });
                    }
                    Err(error) => {
                        tracing::warn!(error = %error, "webhook accept failed");
                    }
                }
            }
        }
    }
    Ok(())
}

async fn handle_connection(
    stream: tokio::net::TcpStream,
    dispatcher: &Dispatcher,
    config: &WebhookConfig,
) -> BotResult<()> {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half);

    let mut request_line = String::new();
    reader
        .read_line(&mut request_line)
        .await
        .map_err(BotError::Io)?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    let mut headers: HashMap<String, String> = HashMap::new();
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).await.map_err(BotError::Io)?;
        if read == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_lowercase(), value.trim().to_string());
        }
    }

    let content_length: usize = headers
        .get("content-length")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body).await.map_err(BotError::Io)?;
    }

    let path_only = path.split('?').next().unwrap_or("");
    let (status, status_text) = if method != "POST" {
        (405, "Method Not Allowed")
    } else if path_only != config.path {
        (404, "Not Found")
    } else if let Some(secret) = &config.secret_token {
        if headers
            .get("x-telegram-bot-api-secret-token")
            .map(|v| v.as_str())
            != Some(secret.as_str())
        {
            (403, "Forbidden")
        } else {
            (200, "OK")
        }
    } else {
        (200, "OK")
    };

    if status == 200 {
        match serde_json::from_slice::<Update>(&body) {
            Ok(update) => {
                if let Err(error) = dispatcher.feed_update(update).await {
                    tracing::error!(error = %error, "handler failed");
                }
            }
            Err(error) => {
                tracing::warn!(error = %error, "webhook body is not a valid update");
            }
        }
    }

    let response = format!(
        "HTTP/1.1 {status} {status_text}\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK"
    );
    write_half
        .write_all(response.as_bytes())
        .await
        .map_err(BotError::Io)?;
    write_half.flush().await.map_err(BotError::Io)?;
    Ok(())
}
