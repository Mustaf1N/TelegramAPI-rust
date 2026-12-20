<div align="center">

![TelegramAPI-rust](assets/banner.png)

# TelegramAPI-rust

[![crates.io](https://img.shields.io/crates/v/telegram-api-rust?style=flat-square)](https://crates.io/crates/telegram-api-rust)
[![docs.rs](https://img.shields.io/docsrs/telegram-api-rust?style=flat-square)](https://docs.rs/telegram-api-rust)
[![CI](https://img.shields.io/github/actions/workflow/status/Mustaf1N/TelegramAPI-rust/ci.yml?style=flat-square)](https://github.com/Mustaf1N/TelegramAPI-rust/actions)
[![MSRV](https://img.shields.io/badge/MSRV-1.75-blue?style=flat-square)](https://www.rust-lang.org/tools/install)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow?style=flat-square)](LICENSE)

[English](README.md) · [Русский](README.ru.md) · [Беларуская](README.be.md)

</div>

A Telegram Bot API framework for Rust that borrows the shape you already know from aiogram and telebot — dispatcher, routers, filters, FSM, middlewares, polling and webhooks — and rebuilds it on Tokio with a small, fast core: one pooled HTTP client, one JSON envelope decoder, retries that honour Telegram's `retry_after`, and no global state anywhere.

```toml
[dependencies]
telegram-api-rust = "0.1"
```

## Why this exists

Writing a Telegram bot in Rust used to mean choosing between a polished framework that hides too much and a raw HTTP client where you hand-roll update loops, command parsing and dialog state yourself. This crate is the middle ground:

- **Familiar structure.** `Bot`, `Dispatcher`, `Router`, filters like `command("start")`, FSM states per chat — the concepts transfer from aiogram/telebot almost one to one.
- **Typed end to end.** Every Bot API method is a Rust call with a typed result (`send_message`, `send_photo`, `answer_inline_query`, ...), and `ApiClient::call` is there for the methods we have not wrapped yet.
- **Built to stay fast.** Connection pooling with HTTP/2, zero-copy envelope decoding through `serde_json`, per-update contexts instead of locks in the hot path, and `panic = "abort"` + fat LTO in the release profile.
- **No magic, no globals.** Handlers get everything through one `Context` value. Clone the bot, share the dispatcher, run ten bots in one process if you want.

## Quick start

Create a bot with [@BotFather](https://t.me/BotFather), put its token into the `BOT_TOKEN` environment variable, and run:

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

That is a working bot: `/start` greets, everything else is echoed. The full version with `/help`, `/ping` and logging is in [`examples/echo_bot.rs`](examples/echo_bot.rs) — run it with `cargo run --example echo_bot`.

## The pieces

| Piece | What it does |
|---|---|
| [`Bot`](https://docs.rs/telegram-api-rust) | The handle your handlers call. Owns the API client and the FSM storage. |
| [`ApiClient`](https://docs.rs/telegram-api-rust/telegram_api/api/struct.ApiClient.html) | The raw client: every method typed, multipart uploads, retries, custom base URL for a local Bot API server. |
| [`Dispatcher`] / [`Router`] | Route updates to handlers. Routers compose, first match wins, handlers are plain async closures. |
| [`filter`] | Conditions: commands, text globs, callback data, chat types, FSM state — plus `and` / `or` / `not` combinators and a trait for your own. |
| [`fsm`] | Per-chat dialog state with a pluggable storage. In-memory for tests and small bots; implement `Storage` for Redis/Postgres. |
| [`middleware`] | Wrap every handler: logging, per-user throttling, friendly error replies, or your own logic. |
| [`Poller`] / [`serve_webhook`](webhook) | Long polling with backoff, or an HTTP webhook server — both stop cleanly on Ctrl+C. |
| [`keyboards`] | Builders for inline and reply keyboards with `.adjust()` row sizing. |

## Examples

| Example | Shows |
|---|---|
| [`echo_bot`](examples/echo_bot.rs) | Commands, command menu, catch-all handler, logging middleware. |
| [`dialog_bot`](examples/dialog_bot.rs) | A real FSM survey: states, stored answers, inline confirm buttons, `/cancel`. |
| [`inline_bot`](examples/inline_bot.rs) | Inline queries answering with article results. |

## Documentation

Longer reads live in [`docs/`](docs/):

- [Getting started](docs/getting-started.md) — token, project setup, first run.
- [Handlers and filters](docs/handlers-and-filters.md) — every registration method and filter, combinators, custom filters.
- [FSM and dialogs](docs/fsm-and-dialogs.md) — states, data bags, writing your own storage.
- [Keyboards and media](docs/keyboards-and-media.md) — builders, uploads, parse modes, escaping user text safely.
- [Middlewares](docs/middlewares.md) — what they see, the built-ins, writing your own.
- [Running your bot](docs/running.md) — polling vs webhooks, local Bot API server, logging, graceful shutdown.
- [API reference](docs/api-reference.md) — the typed methods and the `call()` escape hatch.

Every public item also carries doc comments, so `cargo doc --open` (or [docs.rs](https://docs.rs/telegram-api-rust)) is always up to date with the code.

## Design notes

A few decisions worth knowing before you build on this:

- **Handlers are closures.** `router.on_message(command("start"), |ctx| async move { ... })`. No macros, no derive, no registration attributes — if it compiles, it runs.
- **First match wins.** Routers are tried in inclusion order and handlers in registration order. Put specific filters first, catch-alls last.
- **Errors are values.** Handlers return `BotResult<()>`; the poller logs a failed handler and keeps going, the webhook answers 200 (Telegram retries non-2xx, which is rarely what you want).
- **Retries respect Telegram.** `429` waits for `retry_after`; network errors back off exponentially; other API errors are returned immediately, because Telegram will not change its mind.
- **FSM keys are `(chat_id, user_id)`.** A dialog in two different chats never collides, and the same user can run two dialogs at once.

## Contributing

Issues and pull requests are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) for the setup (`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` should all pass). Security reports go through [SECURITY.md](SECURITY.md), please don't open a public issue for those.

## License

MIT. Do what you want, just keep the notice. See [LICENSE](LICENSE).
