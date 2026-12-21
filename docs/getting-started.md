# Getting started

This guide creates a small bot from scratch: get a token, create a Cargo project and run `main.rs`.

## 1. Get a token

Open Telegram and send `/newbot` to [@BotFather](https://t.me/BotFather). Choose a name and a username ending in `bot`. BotFather will return a token like `123456789:AAE...`.

Keep the token secret. Do not commit it or paste it into public logs. All examples read it from the `BOT_TOKEN` environment variable.

## 2. Create the project

```bash
cargo new my-bot
cd my-bot
cargo add telegram-api-rust tokio --features tokio/full
cargo add tracing-subscriber
```

Or edit `Cargo.toml` directly:

```toml
[dependencies]
telegram-api-rust = "0.1"
tokio = { version = "1", features = ["full"] }
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

Rust 1.75 or newer is required.

## 3. First bot

```rust
use telegram_api::filter::command;
use telegram_api::{Bot, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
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

Send `/start` to the bot in Telegram.

## How it works

- `Bot::new(token)` creates the API handle, HTTP client and default in-memory FSM storage.
- `Router::new("main")` creates a named group of handlers.
- `on_message(command("start"), handler)` registers a handler for `/start`.
- `on_any_message` is the catch-all handler. Handlers are checked in registration order.
- `Dispatcher` runs the routers and `start_polling()` receives updates until Ctrl+C.

## Next steps

- [Handlers and filters](handlers-and-filters.md)
- [FSM and dialogs](fsm-and-dialogs.md)
- Examples: [`echo_bot`](../examples/echo_bot.rs), [`dialog_bot`](../examples/dialog_bot.rs), [`inline_bot`](../examples/inline_bot.rs).
