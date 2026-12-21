use crate::dispatcher::{Dispatcher, UpdateKind};
use crate::error::{BotError, BotResult};
use crate::types::Update;
use serde_json::json;
use std::time::Duration;

pub struct Poller {
    dispatcher: Dispatcher,
    allowed_updates: Vec<String>,
    timeout: i64,
    drop_pending: bool,
    poll_interval_ms: u64,
}

impl Poller {
    pub fn new(dispatcher: Dispatcher) -> Self {
        Self {
            dispatcher,
            allowed_updates: UpdateKind::all()
                .iter()
                .map(|k| k.as_str().to_string())
                .collect(),
            timeout: 30,
            drop_pending: false,
            poll_interval_ms: 0,
        }
    }

    pub fn with_allowed_updates(mut self, kinds: Vec<UpdateKind>) -> Self {
        self.allowed_updates = kinds.iter().map(|k| k.as_str().to_string()).collect();
        self
    }

    pub fn with_timeout(mut self, timeout: i64) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_drop_pending(mut self, drop: bool) -> Self {
        self.drop_pending = drop;
        self
    }

    pub fn with_poll_interval_ms(mut self, ms: u64) -> Self {
        self.poll_interval_ms = ms;
        self
    }

    pub async fn run(self) -> BotResult<()> {
        let bot = self.dispatcher.bot().clone();
        let me = bot.get_me().await?;
        tracing::info!(
            username = me.username.as_deref().unwrap_or(""),
            "starting long polling"
        );
        if let Err(error) = bot.delete_webhook(self.drop_pending).await {
            tracing::warn!(error = %error, "could not delete webhook before polling");
        }

        let mut offset: i64 = 0;
        let mut backoff = Duration::from_millis(200);
        'outer: loop {
            let body = json!({
                "offset": offset,
                "timeout": self.timeout,
                "allowed_updates": self.allowed_updates,
            });
            let updates = tokio::select! {
                _ = tokio::signal::ctrl_c() => {
                    tracing::info!("shutdown signal received, stopping poller");
                    break 'outer;
                }
                result = bot.api().call::<Vec<Update>>("getUpdates", &body) => match result {
                    Ok(updates) => {
                        backoff = Duration::from_millis(200);
                        updates
                    }
                    Err(error) => {
                        let delay = retry_delay(&error, backoff);
                        tracing::warn!(error = %error, delay_ms = delay.as_millis(), "getUpdates failed, backing off");
                        backoff = (backoff * 2).min(Duration::from_secs(30));
                        tokio::select! {
                            _ = tokio::signal::ctrl_c() => { break 'outer; }
                            _ = tokio::time::sleep(delay) => {}
                        }
                        continue 'outer;
                    }
                },
            };
            for update in updates {
                offset = update.update_id + 1;
                if let Err(error) = self.dispatcher.feed_update(update).await {
                    tracing::error!(error = %error, "handler failed");
                }
            }
            if self.poll_interval_ms > 0 {
                tokio::time::sleep(Duration::from_millis(self.poll_interval_ms)).await;
            }
        }
        Ok(())
    }
}

fn retry_delay(error: &BotError, backoff: Duration) -> Duration {
    match error {
        BotError::Api {
            code: 429,
            retry_after,
            ..
        } => Duration::from_secs(retry_after.unwrap_or(1)),
        BotError::Api { .. } => Duration::from_secs(5),
        BotError::Message(_) => Duration::from_secs(1),
        _ => backoff,
    }
}
