# Handlers and filters

A handler is an async closure that receives a `Context`. A filter is a condition checked before the handler runs. Registration order is match order: the dispatcher tries routers in the order they were included, and handlers inside a router in the order they were registered. The first handler whose kind and filters all pass handles the update — and then routing stops.

## Registration methods

Every method below takes a filter (where shown) and a handler closure `|ctx| async move { ... }`, and returns `&mut Router` so registrations chain.

| Method | Listens to | Filter |
|---|---|---|
| `on_message(filter, handler)` | `message` | required |
| `on_any_message(handler)` | `message` | none (catch-all) |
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

For anything unusual there is `router.on(kind, filters, handler)` taking an `UpdateKind` and a `Vec<Box<dyn Filter>>`.

## Built-in filters

Filters live in the `telegram_api::filter` module (most constructors are re-exported at the crate root).

| Constructor | Matches |
|---|---|
| `command("start")` | A `/start` command, including `/start@YourBot` mentions; mentions of other bots are ignored. |
| `commands(&["start", "help"])` | Any of the listed commands. |
| `text("hello *")` | Message text matching a glob pattern (`*` = anything, `?` = one character). |
| `text_equals("yes")` | Message text exactly equal to the string. |
| `contains("refund")` | Message text containing the substring. |
| `callback_data("menu:")` | Callback query whose `data` starts with the prefix. |
| `state_is(&["Survey:name"])` | The conversation's FSM state is one of the listed states. |
| `any_state()` | The conversation is inside the state machine (any state set). |
| `private_chat()` | Private chats only. |
| `group_chat()` | Group and supergroup chats. |
| `chat_type("channel")` | The given Telegram chat type. |
| `has_photo()` | Messages carrying a photo. |
| `has_media()` | Messages with any attachment (photo, document, video, animation, audio, voice, sticker, video note). |
| `from_user(123456789)` | Updates from that specific user id. |
| `filter_fn(closure)` | Your own closure `|ctx| -> BoxFuture<BotResult<bool>>`. |

## Combining filters

Every filter has `.and()`, `.or()` and `.not()` methods (the `FilterExt` trait):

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

`and` short-circuits: the left side failing means the right side is never checked (matters when the right side is `state_is`, which touches storage).

## The `Context` in your handler

`ctx.update` is the raw [`Update`](../src/types.rs) — every field Telegram sent. On top of that:

- `ctx.bot` — the `Bot` handle for API calls outside the current chat.
- `ctx.fsm` — the dialog state of this conversation (see [FSM](fsm-and-dialogs.md)).
- `ctx.command` — `Some(ParsedCommand)` when the message is a command: lower-cased `name`, the rest of the text as `args`, and the `@mention` if any.
- `ctx.chat_id()` / `ctx.user_id()` — extracted ids, `None` where Telegram provides none (inline queries have no chat, channel posts usually have no author).
- `ctx.text()` — message text (or the inline query string for inline updates).
- `ctx.message()` — the message, including the one inside a callback query; `ctx.direct_message()` skips callbacks.
- `ctx.reply(text)` / `ctx.reply_with_markup(text, markup)` — answer in the current chat (including the chat a callback came from).
- `ctx.answer_callback(text)` — stop the loading spinner on a pressed button.
- `ctx.edit_current_text(text)` — rewrite the message the callback came from.

## Errors

Handlers return `BotResult<()>`. Use `?` on API calls. What happens to an error depends on the transport: the poller logs it and moves on to the next update; the webhook server logs it and still answers 200 (Telegram would otherwise redeliver the update, usually duplicating side effects). If you would rather show the user a friendly message, wrap handlers in `error_reply` middleware — see [Middlewares](middlewares.md).

## Writing a custom filter

Implement the `Filter` trait and return a boxed future:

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

For one-off conditions, `filter_fn(|ctx| Box::pin(async move { /* ... */ }))` avoids a struct.
