# FSM and dialogs

Most bots past the echo stage are really state machines: the conversation is in one of a handful of steps, each step collects a piece of data, and at the end something happens with the whole picture. The crate's FSM support mirrors that directly.

## States

A state is just a string. The convention — borrowed from aiogram's `StatesGroup` — is `"Group:name"`, and the `State` type helps you build those without typos:

```rust
use telegram_api::State;

const ASK_NAME: &str = "Survey:name";           // plain strings always work
let confirm = State::new("Survey", "confirm");  // renders as "Survey:confirm"
```

Every conversation is keyed by `(chat_id, user_id)`, so the same person can run the survey in your private chat and in a group at the same time without the dialogs bleeding into each other.

## Working with state in handlers

Handlers reach the state machine through `ctx.fsm`:

```rust
use telegram_api::State;

// enter a state
ctx.fsm.set_state(Some(State::new("Survey", "name"))).await?;

// leave the machine (keeps collected data)
ctx.fsm.set_state(None::<State>).await?;

// read where we are
let current: Option<String> = ctx.fsm.get_state().await?;

// wipe everything — state and data
ctx.fsm.clear().await?;
```

And the data bag, for answers collected along the way:

```rust
ctx.fsm.set("name", &name).await?;                     // name: String
ctx.fsm.set("age", 42).await?;                         // age: u32
let name: Option<String> = ctx.fsm.get("name").await?;
let age: Option<u32> = ctx.fsm.get("age").await?;
```

Values are stored as JSON, so anything `Serialize`/`Deserialize` works: strings, numbers, your own structs.

## Routing by state

`state_is` is a filter, so state handlers look like ordinary handlers:

```rust
use telegram_api::filter::{command, state_is};

router.on_message(command("cancel"), |ctx| async move {
    ctx.fsm.clear().await?;
    ctx.reply("Cancelled.").await?;
    Ok(())
});
router.on_message(state_is(&["Survey:name"]), |ctx| async move {
    let name = ctx.text().unwrap_or("").to_string();
    ctx.fsm.set("name", &name).await?;
    ctx.fsm.set_state(Some(State::new("Survey", "age"))).await?;
    ctx.reply("How old are you?").await?;
    Ok(())
});
```

Register `/cancel` (or any escape hatch) before the state handlers, because matching is first-match-wins. `any_state()` matches when *some* state is set, which is handy for a generic "you are mid-dialog" fallback.

The complete, runnable version is [`examples/dialog_bot.rs`](../examples/dialog_bot.rs) — a three-step survey with an inline confirm button.

## Storage

By default the bot keeps states in a `MemoryStorage`: perfect for tests, demos and small bots, gone on restart. For anything serious, implement the `Storage` trait and hand it to the bot:

```rust
use std::sync::Arc;
use telegram_api::{Bot, MemoryStorage};

let bot = Bot::new(token).with_storage(Arc::new(MemoryStorage::new()));
```

The trait is five async methods (`get_state`, `set_state`, `get`, `set`, `clear`) over a `StorageKey { chat_id, user_id }`; a Redis implementation is a few dozen lines. The signature pattern — methods returning `BoxFuture` — is the standard hand-rolled async-trait shape, chosen so `Arc<dyn Storage>` works without an extra async-trait crate.

Two behaviours to know:

- `set_state(None)` ends the state machine but keeps the data bag. Call `clear()` when the dialog is truly over.
- Storage errors propagate to your handler as `BotError`. If your Redis is down, the handler fails loudly instead of silently losing the dialog — usually what you want.
