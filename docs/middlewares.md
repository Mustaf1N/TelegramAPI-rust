# Middlewares

A middleware wraps a handler. It receives the context and the next handler, and returns a future. It can run code before or after the handler, or stop the chain.

A middleware is a closure wrapped in an `Arc`.

## Registration

Router middlewares apply to handlers in that router. Dispatcher middlewares apply to every router and run as the outer layer.

```rust
use std::time::Duration;
use telegram_api::middleware::{logging, throttle};

let mut router = Router::new("main");
router.middleware(logging());

dispatcher.middleware(throttle(5, Duration::from_secs(10)));
```

## Built-in middlewares

- `logging()`: logs each update and the handler duration.
- `throttle(limit, window)`: allows at most `limit` updates per user in `window`. `throttle_with_message(limit, window, "Slow down")` sends a reply instead.
- `error_reply("Something went wrong, try again later.")`: catches handler errors, logs them and sends the reply.

## Custom middleware

```rust
use std::sync::Arc;

router.middleware(Arc::new(|ctx, next| Box::pin(async move {
    if ctx.user_id() == Some(BANNED_ID) {
        return Ok(());
    }
    next(ctx).await
})));
```

## Order and behavior

- Middlewares run in registration order from the outside in. The first registered middleware sees the update first and the result last.
- Returning without calling `next(ctx)` stops the chain and marks the update as handled.
- `Context` is cloned for each layer.
- Errors from `next(ctx)` propagate unless another middleware catches them. Polling and webhooks log them and continue. See [Running your bot](running.md).
