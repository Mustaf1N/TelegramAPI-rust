# Running your bot

The crate receives updates two ways: long polling and webhooks. Both feed the same dispatcher, both stop cleanly on Ctrl+C, and both are configured in a few lines.

## Long polling (default)

```rust
dispatcher.start_polling().await?;
```

`start_polling` uses `Poller` with defaults: subscribes to every update kind, 30-second long poll, deletes any registered webhook first (polling and webhooks cannot coexist), backs off on network errors and honours Telegram's `retry_after` on `429`.

For control, build the poller yourself:

```rust
use telegram_api::polling::Poller;
use telegram_api::dispatcher::UpdateKind;

let poller = Poller::new(dispatcher)
    .with_allowed_updates(vec![UpdateKind::Message, UpdateKind::CallbackQuery])
    .with_timeout(30)
    .with_drop_pending(false);
poller.run().await?;
```

- `with_allowed_updates` — which update kinds Telegram should send. Subscribing only to what you handle trims pointless traffic.
- `with_timeout` — how long Telegram holds each `getUpdates` request waiting for news.
- `with_drop_pending(true)` — discard updates queued while the bot was down, instead of processing the backlog on restart.

Handler errors during polling are logged (`handler failed`) and the poller moves to the next update; one bad handler cannot kill the bot. Note the offset still advances past the failed update — Telegram considers it delivered, which is what you want for at-most-once handler side effects.

## Webhooks

For bots behind a public HTTPS endpoint, webhooks avoid a permanent long-poll connection:

```rust
use telegram_api::webhook::{serve_webhook, WebhookConfig};

let config = WebhookConfig::new("0.0.0.0:8443".parse().unwrap(), "/webhook")
    .with_secret("s3cr3t-value");
serve_webhook(dispatcher, config).await?;
```

Then tell Telegram where to deliver, once:

```bash
curl "https://api.telegram.org/bot<TOKEN>/setWebhook" \
  -d url=https://your-host.example.com/webhook \
  -d secret_token=s3cr3t-value \
  -d allowed_updates='["message","callback_query"]'
```

Things to know:

- The built-in server speaks plain HTTP. Telegram requires HTTPS on its side, so terminate TLS in front (nginx, Caddy, a cloud load balancer) or run the server inside a private network behind a proxy. This is deliberate: the crate stays dependency-light, and TLS termination is a solved problem outside the bot.
- `secret_token` is checked against the `X-Telegram-Bot-Api-Secret-Token` header Telegram sends. Use it *and* an unguessable path; either alone is weaker than both.
- Each connection runs in its own task, so one slow handler cannot stall deliveries.
- The server answers `200` even when a handler fails. Telegram retries 4xx/5xx deliveries, and a redelivered update usually means duplicated side effects; a logged error is the better trade.

## Local Bot API server

If you need uploads over 50 MB or want to skip the public servers entirely, run Telegram's [local Bot API server](https://github.com/tdlib/telegram-bot-api) and point the client at it:

```rust
let bot = telegram_api::Bot::with_client(
    telegram_api::ApiClient::new(token).with_base_url("http://localhost:8081"),
);
```

Downloads then resolve under `{base_url}/file/bot{token}/...` automatically.

## Logging

Everything goes through the `tracing` facade. Add a subscriber in `main` (the examples use `tracing-subscriber` with `RUST_LOG`):

```bash
RUST_LOG=info cargo run --example echo_bot
RUST_LOG=debug cargo run
```

You will see poller start/stop, retry backoffs (with the delay), throttled updates, and handler failures with the error attached.

## Graceful shutdown

Both transports listen for Ctrl+C (`SIGINT`). In-flight `getUpdates` waits are cancelled, the loop breaks, and `run()` resolves with `Ok(())` — flush your own state in `main` after the call if you need to.
