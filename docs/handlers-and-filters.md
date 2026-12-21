# Handlers and filters

A handler is an async closure that receives a `Context`. A filter is checked before the handler runs. Routers are checked in inclusion order and handlers in registration order. The first matching handler processes the update and routing stops.

## Registration methods

Each method takes a filter where shown and a handler closure `|ctx| async move { ... }`. It returns `&mut Router`.

| Method | Update kind | Filter |
|---|---|---|
| `on_message(filter, handler)` | `message` | required |
| `on_any_message(handler)` | `message` | none |
| `on_edited_message(filter, handler)` | `edited_message` | required |
| `on_channel_post(filter, handler)` | `channel_post` | required |
| `on_callback_query(filter, handler)` | `callback_query` | required |
| `on_any_callback_query(handler)` | `callback_query` | none |
| `on_inline_query(handler)` | `inline_query` | none |
| `on_chosen_inline_result(handler)` | `chosen_inline_result` | none |
| `on_my_chat_member(filter, handler)` | `my_chat_member` | required |
| `on_chat_member(filter, handler)` | `chat_member` | required |
| `on_chat_join_request(filter, handler)` | `chat_join_request` | required |
| `on_poll(handler)` | `poll` | none |
| `on_poll_answer(handler)` | `poll_answer` | none |
| `on_chat_boost(handler)` | `chat_boost` | none |

For custom cases, use `router.on(kind, filters, handler)` with an `UpdateKind` and `Vec<Box<dyn Filter>>`.

## Built-in filters

Filters are in `telegram_api::filter` (most constructors are also re-exported at the crate root).

| Constructor | Matches |
|---|---|
| `command("start")` | A `/start` command, including `/start@YourBot`. Other bot mentions are ignored. |
| `commands(&["start", "help"])` | Any of the listed commands. |
| `text("hello *")` | Message text matching a glob pattern (`*` is any text, `?` is one character). |
| `text_equals("yes")` | Message text equal to the string. |
| `contains("refund")` | Message text containing the substring. |
| `callback_data("menu:")` | Callback data starting with the prefix. |
| `state_is(&["Survey:name"])` | FSM state is one of the listed states. |
| `any_state()` | Any FSM state is set. |
| `private_chat()` | Private chats. |
| `group_chat()` | Groups and supergroups. |
| `chat_type("channel")` | The given chat type. |
| `has_photo()` | Messages with a photo. |
| `has_media()` | Messages with any attachment. |
| `from_user(123456789)` | Updates from a specific user id. |
| `filter_fn(closure)` | Custom closure `|ctx| -> BoxFuture<BotResult<bool>>`. |

## Combining filters

Filters support `.and()`, `.or()` and `.not()` through `FilterExt`:

```rust
use telegram_api::filter::{command, private_chat, FilterExt};

router.on_message(
    command("id").and(private_chat()),
    |ctx| async move {
        if let Some(id) = ctx.user_id() {
            ctx.reply(format!("Your id is {id}")).await?;
        }
        Ok(())
    },
);
```

`and` stops evaluating when the left side returns false.

## The Context

`ctx.update` contains the raw `Update`. The context also provides:

- `ctx.bot`: the `Bot` handle.
- `ctx.fsm`: dialog state for this conversation.
- `ctx.command`: `Some(ParsedCommand)` for commands.
- `ctx.chat_id()` and `ctx.user_id()`: extracted ids, if present.
- `ctx.text()`: message text or inline query string.
- `ctx.message()`: the message, including one from a callback query.
- `ctx.direct_message()`: only real messages.
- `ctx.reply(text)` and `ctx.reply_with_markup(text, markup)`.
- `ctx.answer_callback(text)`: stops the button loading indicator.
- `ctx.edit_current_text(text)`: edits the message that sent a callback.

## Errors

Handlers return `BotResult<()>`. The poller and webhook server log handler errors and continue. Use the `error_reply` middleware if you want to send a reply on error.

## Custom filters

Implement the `Filter` trait:

```rust
use telegram_api::context::Context;
use telegram_api::error::BotResult;
use telegram_api::filter::Filter;
use telegram_api::utils::BoxFuture;

struct MinLength(usize);

impl Filter for MinLength {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        let min = self.0;
        Box::pin(async move {
            Ok(ctx.text().map(|t| t.chars().count() >= min).unwrap_or(false))
        })
    }
}
```

For a one-off condition, `filter_fn` avoids creating a struct.
