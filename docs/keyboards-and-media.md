# Keyboards and media

## Inline keyboards

`InlineKeyboardBuilder` collects buttons into rows. `button()` adds a callback button to the current row, `new_row()` starts a new row, and `adjust()` redistributes rows using the given widths:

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

Use `SendMessageParams::with_reply_markup` or `ctx.reply_with_markup` to attach a keyboard. For manual rows, use `inline_button(text, data)` and `url_button(text, url)` with `.row(vec![...])`.

Prefix callback data values (`"vote:yes"`, `"page:3"`) and match them with `callback_data("vote:")` or `callback_data("page:")`.

## Reply keyboards

`ReplyKeyboardBuilder` works the same way and also provides `contact_button` and `location_button`. Modifiers include `.resize(true)`, `.one_time(true)` and `.placeholder("Type here...")`. Remove a keyboard with `ReplyMarkup::remove()`.

## Sending media by reference

If Telegram already knows the file, send a `file_id` or URL with the parameter structs:

```rust
use telegram_api::params::SendPhotoParams;

ctx.bot.send_photo(
    SendPhotoParams::new(chat_id, file_id).with_caption("Here it is"),
).await?;
```

The same pattern works for documents, video, animations, audio and voice. `send_media_group` accepts `InputMedia` values.

## Uploading bytes

Use the `*_bytes` methods for multipart uploads:

```rust
ctx.bot
    .send_photo_bytes(chat_id, png_bytes, "chart.png", Some("Sales, December"))
    .await?;
ctx.bot
    .send_document_bytes(chat_id, pdf_bytes, "report.pdf", Some("Your report"))
    .await?;
```

The public Bot API limits uploads to 50 MB. For larger files, run a local Bot API server and set its URL with `with_base_url`. See [Running your bot](running.md).

To download a file, call `bot.get_file(file_id)` and then `bot.download_file(&file.file_path)`.

## Formatting and escaping

Enable Telegram formatting with `SendMessageParams::with_parse_mode(ParseMode::Html)` or `ParseMode::MarkdownV2`. Escape user text before inserting it into formatted messages:

```rust
use telegram_api::utils::{escape_html, escape_markdown_v2};

let greeting = format!("Hello, {}!", escape_html(&user.first_name));
```

Use `escape_html` for HTML mode and `escape_markdown_v2` for MarkdownV2.

## Polls, dice, locations and invoices

Typed helpers cover `send_poll` (including `SendPollParams::quiz(...)`), `send_dice`, `send_location`, `send_venue`, `send_contact` and `send_invoice` with `LabeledPrice` options. For methods that are not wrapped, use `bot.api().call("methodName", &params)`.
