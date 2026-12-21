# Running your bot

Updates can be received through long polling or webhooks. Both use the same dispatcher and stop on Ctrl+C.

## Long polling

```rust
dispatcher.start_polling().await?;
```

`start_polling` uses default `Poller` settings: all update kinds, a 30 second long poll, deleting any existing webhook first, backoff on network errors and `retry_after` handling on `429`.

To configure it manually:

```rust
use telegram_api::polling::Poller;
use telegram_api::dispatcher::UpdateKind;

let poller = Poller::new(dispatcher)
    .with_allowed_updates(vec![UpdateKind::Message, UpdateKind::CallbackQuery])
    .with_timeout(30)
    .with_drop_pending(false);
poller.run().await?;
```

Options:

- `with_allowed_updates`: update kinds to subscribe to.
- `with_timeout`: how long Telegram keeps the `getUpdates` request open.
- `with_drop_pending(true)`: discard updates queued while the bot was offline.

Handler errors are logged as `handler failed` and polling continues with the next update. The update offset still advances.

## Webhooks

For a public HTTPS endpoint:

```rust
use telegram_api::webhook::{serve_webhook, WebhookConfig};

let config = WebhookConfig::new("0.0.0.0:8443".parse().unwrap(), "/webhook")
    .with_secret("s3cr3t-value");
serve_webhook(dispatcher, config).await?;
```

Register the URL with Telegram:

```bash
curl "https://api.telegram.org/bot<TOKEN>/setWebhook" \
  -d url=https://your-host.example.com/webhook \
  -d secret_token=s3cr3t-value \
  -d allowed_updates='["message","callback_query"]'
```

Notes:

- The built-in server uses plain HTTP. Put nginx, Caddy or another reverse proxy with TLS in front of it.
- `secret_token` is checked against the `X-Telegram-Bot-Api-Secret-Token` header.
- Each connection runs in its own task.
- The server returns `200` even when a handler fails, because Telegram retries non-2xx responses.

## Local Bot API server

For uploads over 50 MB, run a [local Bot API server](https://github.com/tdlib/telegram-bot-api) and configure the client:

```rust
let bot = telegram_api::Bot::with_client(
    telegram_api::ApiClient::new(token).with_base_url("http://localhost:8081"),
);
```

File downloads use `{base_url}/file/bot{token}/...`.

## Logging

The crate uses the `tracing` facade. Add a subscriber in `main`:

```bash
RUST_LOG=info cargo run --example echo_bot
RUST_LOG=debug cargo run
```

## Graceful shutdown

Both transports listen for Ctrl+C. Active `getUpdates` calls are cancelled, the loop exits and `run()` returns `Ok(())`.
