# Keyboards and media

## Inline keyboards

`InlineKeyboardBuilder` collects buttons into rows. `button()` appends a callback button to the current row, `new_row()` starts a fresh one, and `adjust()` re-lays everything into rows of the given widths (cycling: `adjust(&[2, 1])` gives rows of 2, 1, 2, 1...):

```rust
use telegram_api::keyboards::InlineKeyboardBuilder;

let keyboard = InlineKeyboardBuilder::new()
    .button("Yes", "vote:yes")
    .button("No", "vote:no")
    .button("Docs", "vote:docs")
    .adjust(&[2, 1])
    .build();

ctx.reply_with_markup("How was it?", keyboard).await?;
```

Attach it to any send with `SendMessageParams::with_reply_markup`, or use `ctx.reply_with_markup(text, markup)` in handlers. Buttons themselves come from `inline_button(text, data)` and `url_button(text, url)` when you build rows by hand with `.row(vec![...])`.

Prefix your `callback_data` values (`"vote:yes"`, `"page:3"`, `"admin:ban:42"`) and filter with `callback_data("vote:")` — it is the simplest routing scheme that scales.

## Reply keyboards

`ReplyKeyboardBuilder` works the same way, plus buttons that ask Telegram to share the user's phone or location (`contact_button`, `location_button`), and modifiers `.resize(true)`, `.one_time(true)` and `.placeholder("Type here...")`. Removing a keyboard is one line: `ReplyMarkup::remove()`.

## Sending media by reference

When Telegram already knows a file (a `file_id` from an incoming message, a URL), send it directly through the typed params:

```rust
use telegram_api::params::SendPhotoParams;

ctx.bot.send_photo(
    SendPhotoParams::new(chat_id, file_id).with_caption("Here it is"),
).await?;
```

The same pattern exists for documents, video, animations, audio and voice. `send_media_group` takes `InputMedia` values (`InputMedia::photo(...)`, `InputMedia::video(...)`, with `.with_caption(...)`).

## Uploading bytes

For files that exist only in your process, the `*_bytes` methods send multipart uploads:

```rust
ctx.bot
    .send_photo_bytes(chat_id, png_bytes, "chart.png", Some("Sales, December"))
    .await?;
ctx.bot
    .send_document_bytes(chat_id, pdf_bytes, "report.pdf", Some("Your report"))
    .await?;
```

Note the public Bot API caps uploads at 50 MB. For larger files run a local Bot API server and point the client at it (`with_base_url`) — see [Running your bot](running.md).

Downloading what the user sent is the mirror pair: `bot.get_file(file_id)` returns a `File` with a `file_path`, and `bot.download_file(&file.file_path)` fetches the bytes.

## Formatting and escaping

`SendMessageParams::with_parse_mode(ParseMode::Html)` switches on Telegram's HTML formatting. The catch is user text: anything a person types must be escaped before it goes into a template, or their `<` breaks your markup (and, in the worst case, lets them inject formatting). Two helpers cover the common cases:

```rust
use telegram_api::utils::{escape_html, escape_markdown_v2};

let greeting = format!("Hello, {}!", escape_html(&user.first_name));
```

`escape_markdown_v2` escapes every reserved punctuation character for MarkdownV2. Rule of thumb: escape every piece of user-controlled text, always, no exceptions for "trusted" names — people name themselves strange things.

## Polls, dice, locations, invoices

Typed helpers cover the rest of the send surface: `send_poll` (with `SendPollParams::quiz(...)` for quizzes with a correct answer), `send_dice`, `send_location`, `send_venue`, `send_contact`, and `send_invoice` with `LabeledPrice` options. Anything not wrapped is one `bot.api().call("methodName", &params)` away.
