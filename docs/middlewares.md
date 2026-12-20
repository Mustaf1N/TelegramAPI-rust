# Middlewares

A middleware wraps a handler: it sees the context before the handler runs and the result after, and it decides whether the handler runs at all. Middlewares are where cross-cutting concerns live — logging, throttling, error presentation, metrics — instead of being copy-pasted into every handler.

A middleware is a plain closure (wrapped in an `Arc`): it gets the context and the next handler, and returns a future.

## Registration

Middlewares come in two scopes. Router middlewares wrap only that router's handlers; dispatcher (global) middlewares wrap everything. Global ones are the outermost layer.

```rust
use std::time::Duration;
use telegram_api::middleware::{logging, throttle};

let mut router = Router::new("main");
router.middleware(logging()); // this router only

dispatcher.middleware(throttle(5, Duration::from_secs(10)));
```

## Built-ins

- **`logging()`** — logs each update (kind, chat, user) and how long the handler took.
- **`throttle(limit, window)`** — at most `limit` updates per `window` per user; the rest never reach handlers. `throttle_with_message(limit, window, "Slow down a bit")` replies instead of staying silent.
- **`error_reply("Something went wrong, try again later.")`** — catches handler errors, logs them, and answers the user with the given text instead of propagating.

## Writing your own

```rust
use std::sync::Arc;

router.middleware(Arc::new(|ctx, next| Box::pin(async move {
    if ctx.user_id() == Some(BANNED_ID) {
        return Ok(()); // silently drop
    }
    next(ctx).await
})));
```

Timing, metrics, feature flags — same shape: do something, call `next(ctx).await`, optionally do something after.

## Order and behaviour

- Registration order is execution order from the outside in: the first registered middleware is the first to see the update and the last to see the result.
- A middleware that returns without calling `next(ctx)` stops the chain — the update counts as handled.
- The `Context` is cloned per layer, so middlewares cannot corrupt each other's view of the update.
- Errors from `next(ctx)` propagate up unless a middleware catches them (see `error_reply`). In polling they are logged and the loop continues; see [Running your bot](running.md).
