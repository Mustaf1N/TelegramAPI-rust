use crate::context::Context;
use crate::dispatcher::{HandlerFn, UpdateKind};
use crate::error::BotResult;
use crate::utils::BoxFuture;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// A middleware wraps a handler: it sees the context before and after,
/// and decides whether the handler runs at all. Plain closure, e.g.
/// `Arc::new(|ctx, next| Box::pin(async move { next(ctx).await }))`.
pub type Middleware =
    Arc<dyn Fn(Context, HandlerFn) -> BoxFuture<'static, BotResult<()>> + Send + Sync>;

/// Logs every update and how long its handler took.
pub fn logging() -> Middleware {
    Arc::new(|ctx, next| {
        Box::pin(async move {
            let kind = UpdateKind::from_update(&ctx.update)
                .map(|k| k.as_str())
                .unwrap_or("unknown");
            let start = Instant::now();
            tracing::info!(
                update_kind = kind,
                chat_id = ctx.chat_id(),
                user_id = ctx.user_id(),
                "update received"
            );
            let result = next(ctx).await;
            tracing::info!(
                update_kind = kind,
                elapsed_ms = start.elapsed().as_millis(),
                "update handled"
            );
            result
        })
    })
}

/// At most `limit` updates per `window` per user; the rest are dropped.
pub fn throttle(limit: u32, window: Duration) -> Middleware {
    throttle_inner(limit, window, None)
}

/// Same as `throttle`, but over-limit users get a reply.
pub fn throttle_with_message(
    limit: u32,
    window: Duration,
    message: impl Into<String> + Send + 'static,
) -> Middleware {
    throttle_inner(limit, window, Some(message.into()))
}

fn throttle_inner(limit: u32, window: Duration, message: Option<String>) -> Middleware {
    let limit = limit.max(1);
    let buckets: Arc<Mutex<HashMap<i64, VecDeque<Instant>>>> = Arc::new(Mutex::new(HashMap::new()));
    Arc::new(move |ctx, next| {
        let buckets = buckets.clone();
        let message = message.clone();
        Box::pin(async move {
            let key = ctx.user_id().or_else(|| ctx.chat_id()).unwrap_or(0);
            let over_limit = {
                let mut buckets = buckets.lock().await;
                let now = Instant::now();
                let queue = buckets.entry(key).or_default();
                while let Some(front) = queue.front() {
                    if now.duration_since(*front) >= window {
                        queue.pop_front();
                    } else {
                        break;
                    }
                }
                if queue.len() >= limit as usize {
                    true
                } else {
                    queue.push_back(now);
                    false
                }
            };
            if over_limit {
                tracing::warn!(user_id = key, limit, "throttled update dropped");
                if let (Some(text), Some(chat_id)) = (message, ctx.chat_id()) {
                    let _ = ctx.bot.send_text(chat_id, text).await;
                }
                return Ok(());
            }
            next(ctx).await
        })
    })
}

/// Handler errors become a friendly reply instead of propagating.
pub fn error_reply(text: impl Into<String> + Send + 'static) -> Middleware {
    let text = text.into();
    Arc::new(move |ctx, next| {
        let text = text.clone();
        Box::pin(async move {
            match next(ctx.clone()).await {
                Ok(()) => Ok(()),
                Err(error) => {
                    tracing::error!(error = %error, "handler failed");
                    if let Some(chat_id) = ctx.chat_id() {
                        let _ = ctx.bot.send_text(chat_id, text).await;
                    }
                    Ok(())
                }
            }
        })
    })
}
