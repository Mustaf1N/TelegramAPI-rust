# FSM and dialogs

FSM support stores a state and a JSON data bag for each `(chat_id, user_id)` pair.

## States

A state is a string. `State` helps build names in the form `"Group:name"`:

```rust
use telegram_api::State;

const ASK_NAME: &str = "Survey:name";
let confirm = State::new("Survey", "confirm");
```

The same user can have separate dialogs in different chats because the key includes both ids.

## Using state in handlers

Handlers access the state through `ctx.fsm`:

```rust
use telegram_api::State;

ctx.fsm.set_state(Some(State::new("Survey", "name"))).await?;

ctx.fsm.set_state(None::<State>).await?;

let current: Option<String> = ctx.fsm.get_state().await?;

ctx.fsm.clear().await?;
```

The data bag stores any `Serialize` / `Deserialize` value:

```rust
ctx.fsm.set("name", &name).await?;
ctx.fsm.set("age", 42).await?;
let name: Option<String> = ctx.fsm.get("name").await?;
let age: Option<u32> = ctx.fsm.get("age").await?;
```

## Routing by state

`state_is` is a normal filter:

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

Register `/cancel` before state handlers because the first matching handler wins. `any_state()` matches when any state is set.

A complete example is in [`examples/dialog_bot.rs`](../examples/dialog_bot.rs).

## Storage

The default storage is `MemoryStorage`. It is lost when the process exits. For persistent dialogs, implement `Storage`:

```rust
use std::sync::Arc;
use telegram_api::{Bot, MemoryStorage};

let bot = Bot::new(token).with_storage(Arc::new(MemoryStorage::new()));
```

The trait has five async methods: `get_state`, `set_state`, `get`, `set` and `clear`. Keys are `StorageKey { chat_id, user_id }`. Methods return `BoxFuture` so the trait works with `Arc<dyn Storage>` without an async-trait crate.

`set_state(None)` leaves the state machine but keeps the data bag. Call `clear()` to remove both state and data. Storage errors are returned to the handler as `BotError`.
