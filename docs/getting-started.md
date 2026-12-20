# Getting started

This page walks you from an empty folder to a running bot: getting a token, setting up the project, and the shape of a minimal `main.rs`. If you have shipped a Rust bot before, skim it — the interesting bits are how handlers and dispatch are wired.

## 1. Get a token from BotFather

Open Telegram, talk to [@BotFather](https://t.me/BotFather), send `/newbot`, pick a name and a username ending in `bot`. He answers with a token like `123456789:AAE...`. That token is the only credential your bot has — keep it out of git, out of chat logs, out of shell history you share. Every example in this repository reads it from the `BOT_TOKEN` environment variable.

## 2. Create the project

```bash
cargo new my-bot
cd my-bot
cargo add telegram-api-rust tokio --features tokio/full
cargo add tracing-subscriber
```

Or by hand in `Cargo.toml`:

```toml
[dependencies]
telegram-api-rust = "0.1"
tokio = { version = "1", features = ["full"] }
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

Rust 1.75 or newer is required. The crate is async on Tokio; you do not need anything else to talk to Telegram, though `tracing-subscriber` makes logs readable.

## 3. Your first bot

```rust
use telegram_api::filter::command;
use telegram_api::{Bot, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    // Logs go to stdout; RUST_LOG=debug turns on more of them.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let bot = Bot::new(std::env::var("BOT_TOKEN").expect("BOT_TOKEN is not set"));

    let mut router = Router::new("main");
    router.on_message(command("start"), |ctx| async move {
        ctx.reply("Hello from Rust!").await?;
        Ok(())
    });
    router.on_any_message(|ctx| async move {
        if let Some(text) = ctx.text().map(|t| t.to_string()) {
            ctx.reply(format!("Echo: {text}")).await?;
        }
        Ok(())
    });

    let mut dispatcher = Dispatcher::new(bot);
    dispatcher.include_router(router);
    dispatcher.start_polling().await
}
```

Run it:

```bash
BOT_TOKEN=123456789:AAE... cargo run
```

Then open the bot in Telegram and send `/start`.

## What just happened

- `Bot::new(token)` builds the API handle. It owns a connection-pooled HTTP client and an in-memory FSM storage.
- `Router::new("main")` is a named bundle of handlers. The name shows up in logs and is handy when a bot grows.
- `on_message(command("start"), handler)` registers a handler guarded by a filter. The handler is a plain async closure receiving a [`Context`](../src/context.rs).
- `on_any_message` is the catch-all. Registration order is match order, so the specific command handler wins over the catch-all.
- `Dispatcher::new(bot)` + `include_router` wires routers together; `start_polling()` asks Telegram for updates (long polling) and feeds them through the routers until Ctrl+C.

## Where to go next

- [Handlers and filters](handlers-and-filters.md) — everything you can listen to and every condition you can attach.
- [FSM and dialogs](fsm-and-dialogs.md) — multi-step conversations.
- The bundled [`echo_bot`](../examples/echo_bot.rs), [`dialog_bot`](../examples/dialog_bot.rs) and [`inline_bot`](../examples/inline_bot.rs) examples are the fastest way to see working code.
