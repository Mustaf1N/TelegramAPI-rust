<div align="center">

![TelegramAPI-rust](assets/banner.png)

# TelegramAPI-rust

[![crates.io](https://img.shields.io/crates/v/telegram-api-rust?style=flat-square)](https://crates.io/crates/telegram-api-rust)
[![docs.rs](https://img.shields.io/docsrs/telegram-api-rust?style=flat-square)](https://docs.rs/telegram-api-rust)
[![CI](https://img.shields.io/github/actions/workflow/status/Mustaf1N/TelegramAPI-rust/ci.yml?style=flat-square)](https://github.com/Mustaf1N/TelegramAPI-rust/actions)
[![MSRV](https://img.shields.io/badge/MSRV-1.75-blue?style=flat-square)](https://www.rust-lang.org/tools/install)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow?style=flat-square)](LICENSE)

[English](README.md) | [Русский](README.ru.md) | [Беларуская](README.be.md)

</div>

Async Telegram Bot API framework for Rust, built on Tokio. It provides a bot handle, dispatcher, routers, filters, FSM storage, middlewares, long polling and a small webhook server. The HTTP client is pooled, API errors are typed, and retries respect Telegram's `retry_after`.

```toml
[dependencies]
telegram-api-rust = "0.1"
```

## Quick start

Create a bot with [@BotFather](https://t.me/BotFather), set `BOT_TOKEN`, and run:

```rust
use telegram_api::filter::command;
use telegram_api::{Bot, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    let bot = Bot::new(std::env::var("BOT_TOKEN").expect("BOT_TOKEN is not set"));

    let mut router = Router::new("main");
    router.on_message(command("start"), |ctx| async move {
        ctx.reply("Hello! Send me anything and I will echo it back.").await?;
        Ok(())
    });
    router.on_any_message(|ctx| async move {
        if let Some(text) = ctx.text().map(|t| t.to_string()) {
            ctx.reply(format!("You said: {text}")).await?;
        }
        Ok(())
    });

    let mut dispatcher = Dispatcher::new(bot);
    dispatcher.include_router(router);
    dispatcher.start_polling().await
}
```

A complete example with `/help`, `/ping` and logging is in [`examples/echo_bot.rs`](examples/echo_bot.rs). Run it with `cargo run --example echo_bot`.

## Overview

| Part | Purpose |
|---|---|
| `Bot` | Client handle used by handlers. Owns the API client and FSM storage. |
| `ApiClient` | Raw typed client with multipart uploads, retries and a custom base URL. |
| `Dispatcher` / `Router` | Routes updates to handlers. Routers are checked in order and the first match wins. |
| `filter` | Command, text, callback data, chat type and FSM filters with `and` / `or` / `not` combinators. |
| `fsm` | Per-chat dialog state with a `Storage` trait and an in-memory implementation. |
| `middleware` | Logging, throttling and error reply wrappers, plus custom middlewares. |
| `Poller` / `serve_webhook` | Long polling with backoff or an HTTP webhook server. Both stop on Ctrl+C. |
| `keyboards` | Builders for inline and reply keyboards. |

## Examples

| Example | Content |
|---|---|
| [`echo_bot`](examples/echo_bot.rs) | Commands, command menu, catch-all handler and logging middleware. |
| [`dialog_bot`](examples/dialog_bot.rs) | FSM survey with stored answers, inline buttons and `/cancel`. |
| [`inline_bot`](examples/inline_bot.rs) | Inline queries returning article results. |

## Documentation

More information is in [`docs/`](docs/):

- [Getting started](docs/getting-started.md)
- [Handlers and filters](docs/handlers-and-filters.md)
- [FSM and dialogs](docs/fsm-and-dialogs.md)
- [Keyboards and media](docs/keyboards-and-media.md)
- [Middlewares](docs/middlewares.md)
- [Running your bot](docs/running.md)
- [API reference](docs/api-reference.md)

## Notes

- Handlers are plain async closures registered on routers. There are no macros or attributes.
- The first matching handler handles the update.
- Handlers return `BotResult<()>`. Polling and webhooks log handler errors and continue.
- `429` responses wait for `retry_after`. Network errors use exponential backoff. Other API errors are returned immediately.
- FSM state is keyed by `(chat_id, user_id)`.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Security issues should follow [SECURITY.md](SECURITY.md).

## License

MIT. See [LICENSE](LICENSE).
