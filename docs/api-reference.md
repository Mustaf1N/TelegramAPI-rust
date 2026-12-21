# API reference

There are two API layers. `Bot` (and `ctx.bot`) has helpers for common methods. `ApiClient` contains the typed methods, multipart uploads and the generic `call` method.

## Bot helpers

`send_message`, `send_text`, `edit_message_text`, `delete_message`, `send_photo`, `send_document`, `send_video`, `send_photo_bytes`, `send_document_bytes`, `answer_inline_query`, `get_file`, `download_file`, `set_my_commands`, `delete_webhook`, `get_me`, `api()` and `storage()`.

Handlers usually use `ctx.reply(...)`, `ctx.reply_with_markup(...)`, `ctx.answer_callback(...)` and `ctx.edit_current_text(...)`.

## ApiClient methods

| Group | Methods |
|---|---|
| Account | `get_me`, `delete_webhook`, `get_webhook_info` |
| Messages | `send_message`, `edit_message_text`, `delete_message`, `forward_message`, `copy_message`, `pin_chat_message`, `unpin_chat_message`, `unpin_all_chat_messages`, `send_chat_action`, `answer_callback_query` |
| Media | `send_photo`, `send_document`, `send_video`, `send_animation`, `send_audio`, `send_voice`, `send_video_note`, `send_sticker`, `send_media_group`, `send_location`, `send_venue`, `send_contact`, `send_poll`, `send_dice`, `edit_message_media`, `edit_message_caption`, `edit_message_reply_markup` |
| Uploads | `send_photo_bytes`, `send_document_bytes`, `send_video_bytes`, `send_audio_bytes`, `send_voice_bytes` |
| Inline | `answer_inline_query` |
| Chats | `get_chat`, `get_chat_member`, `get_chat_members_count`, `leave_chat`, `kick_chat_member`, `unban_chat_member`, `restrict_chat_member`, `promote_chat_member`, `export_chat_invite_link`, `set_chat_title`, `set_chat_description`, `set_chat_sticker_set`, `delete_chat_sticker_set`, `approve_chat_join_request`, `decline_chat_join_request` |
| Files | `get_file`, `download_file` |
| Commands | `set_my_commands`, `get_my_commands`, `delete_my_commands` |
| Payments | `send_invoice`, `answer_pre_checkout_query`, `answer_shipping_query` |
| Forum topics | `edit_forum_topic`, `close_forum_topic`, `reopen_forum_topic`, `delete_forum_topic` |
| Other | `close`, `logout` |

Complex methods take a struct from `params` (`SendMessageParams`, `SendPollParams`, `SendInvoiceParams`, ...) created with `::new(...)` and `with_*` methods. Simple methods take plain arguments.

## Using call

For methods that are not wrapped:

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

`call` sends JSON, checks the `{ok, result}` envelope, deserializes `result` into `T` and applies the retry policy.

## Configuration

```rust
let client = telegram_api::ApiClient::new(token)
    .with_base_url("http://localhost:8081")
    .with_max_retries(5);
let bot = telegram_api::Bot::with_client(client);
```

Change the FSM storage with `Bot::with_storage(...)`.

## Errors

Methods return `BotResult<T>` (`Result<T, BotError>`).

| Variant | Meaning |
|---|---|
| `BotError::Api { method, code, description, retry_after }` | Telegram returned `ok: false`. `retry_after` is set for 429. |
| `BotError::Http(reqwest::Error)` | Network or HTTP failure. |
| `BotError::Json(serde_json::Error)` | Response body did not match the expected type. |
| `BotError::Io(std::io::Error)` | Local I/O error. |
| `BotError::Handler(String)` | Handler returned an error. |
| `BotError::Message(String)` | Local error described as text. |
