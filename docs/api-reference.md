# API reference

There are two levels of API access. `Bot` (and `Context.bot`) offers ergonomic helpers for the methods bots use every day. `ApiClient` exposes the full surface: a typed method for everything the crate wraps, multipart uploads, and a generic `call` for the rest.

## `Bot` helpers

Most-used first: `send_message`, `send_text`, `edit_message_text`, `delete_message`, `send_photo`, `send_document`, `send_video`, `send_photo_bytes`, `send_document_bytes`, `answer_inline_query`, `get_file`, `download_file`, `set_my_commands`, `delete_webhook`, `get_me`, plus `api()` for the raw client (every other wrapped method lives there) and `storage()` for the FSM storage.

Handlers usually do not need even these directly: `ctx.reply(...)`, `ctx.reply_with_markup(...)`, `ctx.answer_callback(...)` and `ctx.edit_current_text(...)` cover the everyday paths.

## `ApiClient` methods

| Group | Methods |
|---|---|
| Account | `get_me`, `delete_webhook`, `get_webhook_info` |
| Messages | `send_message`, `edit_message_text`, `delete_message`, `forward_message`, `copy_message`, `pin_chat_message`, `unpin_chat_message`, `unpin_all_chat_messages`, `send_chat_action`, `answer_callback_query` |
| Media | `send_photo`, `send_document`, `send_video`, `send_animation`, `send_audio`, `send_voice`, `send_video_note`, `send_sticker`, `send_media_group`, `send_location`, `send_venue`, `send_contact`, `send_poll`, `send_dice`, `edit_message_media`, `edit_message_caption`, `edit_message_reply_markup` |
| Uploads (multipart) | `send_photo_bytes`, `send_document_bytes`, `send_video_bytes`, `send_audio_bytes`, `send_voice_bytes` |
| Inline | `answer_inline_query` |
| Chats | `get_chat`, `get_chat_member`, `get_chat_members_count`, `leave_chat`, `kick_chat_member`, `unban_chat_member`, `restrict_chat_member`, `promote_chat_member`, `export_chat_invite_link`, `set_chat_title`, `set_chat_description`, `set_chat_sticker_set`, `delete_chat_sticker_set`, `approve_chat_join_request`, `decline_chat_join_request` |
| Files | `get_file`, `download_file` |
| Command menu | `set_my_commands`, `get_my_commands`, `delete_my_commands` |
| Payments | `send_invoice`, `answer_pre_checkout_query`, `answer_shipping_query` |
| Forum topics | `edit_forum_topic`, `close_forum_topic`, `reopen_forum_topic`, `delete_forum_topic` |
| Misc | `close`, `logout` |

Complex methods take a params struct from the `params` module (`SendMessageParams`, `SendPollParams`, `SendInvoiceParams`, ...), built with `::new(...)` and chained `with_*` methods. Simple methods take plain arguments.

## The `call` escape hatch

For methods the crate has not wrapped, or fields you want raw:

```rust
use serde::Serialize;

#[derive(Serialize)]
struct SetReactionParams {
    chat_id: i64,
    message_id: i64,
    reaction: serde_json::Value,
}

let ok: bool = bot.api().call("setMessageReaction", &SetReactionParams {
    chat_id: 123,
    message_id: 42,
    reaction: serde_json::json!([{"type": "emoji", "emoji": "👍"}]),
}).await?;
```

`call` posts JSON, unwraps Telegram's `{ok, result}` envelope, decodes `result` into your `T`, and applies the retry policy (honour `retry_after` on 429, exponential backoff on network errors).

## Configuration

```rust
let client = telegram_api::ApiClient::new(token)
    .with_base_url("http://localhost:8081")  // local Bot API server
    .with_max_retries(5);
let bot = telegram_api::Bot::with_client(client);
```

Swap the FSM storage afterwards with `Bot::with_storage(...)`.

## Errors

Everything returns `BotResult<T>` (`Result<T, BotError>`):

| Variant | Meaning |
|---|---|
| `BotError::Api { method, code, description, retry_after }` | Telegram answered with `ok: false`. `retry_after` is set on 429. |
| `BotError::Http(reqwest::Error)` | Transport failure (DNS, timeout, reset). |
| `BotError::Json(serde_json::Error)` | A response body did not match the expected shape. |
| `BotError::Io(std::io::Error)` | Local I/O trouble (webhook socket, files). |
| `BotError::Handler(String)` | Your handler reported an error on purpose (`return Err("...".into())`). |
| `BotError::Message(String)` | A local problem described as text (e.g. replying to an update with no chat). |
