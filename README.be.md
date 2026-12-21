<div align="center">

![TelegramAPI-rust](assets/banner.png)

# TelegramAPI-rust

[![crates.io](https://img.shields.io/crates/v/telegram-api-rust?style=flat-square)](https://crates.io/crates/telegram-api-rust)
[![docs.rs](https://img.shields.io/docsrs/telegram-api-rust?style=flat-square)](https://docs.rs/telegram-api-rust)
[![CI](https://img.shields.io/github/actions/workflow/status/Mustaf1N/TelegramAPI-rust/ci.yml?style=flat-square)](https://github.com/Mustaf1N/TelegramAPI-rust/actions)
[![MSRV](https://img.shields.io/badge/MSRV-1.75-blue?style=flat-square)](https://www.rust-lang.org/tools/install)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow?style=flat-square)](LICENSE)

[English](README.md) | [Русский](README.ru.md) | [Беларуская](README.be.md)

</div>

Асінхронны фрэймворк для Telegram Bot API на Rust паверх Tokio. Унутры ёсць бот, дыспетчар, роўтары, фільтры, FSM-сховішча, мілдвэры, long polling і невялікі сервер вэбхукаў. HTTP-кліент перавыкарыстоўвае злучэнні, памылкі API тыпізаваныя, а паўторы ўлічваюць `retry_after`.

```toml
[dependencies]
telegram-api-rust = "0.1"
```

## Хуткі старт

Стварыце бота праз [@BotFather](https://t.me/BotFather), задайце `BOT_TOKEN` і запусціце:

```rust
use telegram_api::filter::command;
use telegram_api::{Bot, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    let bot = Bot::new(std::env::var("BOT_TOKEN").expect("BOT_TOKEN is not set"));

    let mut router = Router::new("main");
    router.on_message(command("start"), |ctx| async move {
        ctx.reply("Прывітанне! Напішы што-небудзь, і я ўсё паўтару.").await?;
        Ok(())
    });
    router.on_any_message(|ctx| async move {
        if let Some(text) = ctx.text().map(|t| t.to_string()) {
            ctx.reply(format!("Ты напісаў: {text}")).await?;
        }
        Ok(())
    });

    let mut dispatcher = Dispatcher::new(bot);
    dispatcher.include_router(router);
    dispatcher.start_polling().await
}
```

Поўны прыклад з `/help`, `/ping` і лагаваннем знаходзіцца ў [`examples/echo_bot.rs`](examples/echo_bot.rs). Запуск: `cargo run --example echo_bot`.

## Склад

| Частка | Прызначэнне |
|---|---|
| `Bot` | Кліент для хэндлераў. Захоўвае API-кліент і FSM-сховішча. |
| `ApiClient` | Тыпізаваны кліент Bot API: multipart-загрузкі, паўторы, свой base URL. |
| `Dispatcher` / `Router` | Маршрутызацыя абнаўленняў. Роўтары правяраюцца па чарзе, перамагае першае супадзенне. |
| `filter` | Фільтры каманд, тэксту, callback data, тыпу чату і стану FSM, а таксама `and` / `or` / `not`. |
| `fsm` | Стан дыялогу на чат: трэйт `Storage` і сховішча ў памяці. |
| `middleware` | Лагаванне, тротлінг, адказ на памылку і свае абгорткі. |
| `Poller` / `serve_webhook` | Long polling з бэкофам або HTTP-сервер для вэбхукаў. Абодва спыняюцца па Ctrl+C. |
| `keyboards` | Зборка inline- і reply-клавіятур. |

## Прыклады

| Прыклад | Што паказвае |
|---|---|
| [`echo_bot`](examples/echo_bot.rs) | Каманды, меню каманд, catch-all хэндлер і лагаванне. |
| [`dialog_bot`](examples/dialog_bot.rs) | FSM-апытанне: станы, адказы, inline-кнопкі і `/cancel`. |
| [`inline_bot`](examples/inline_bot.rs) | Inline-запыты з адказамі-артыкуламі. |

## Дакументацыя

Падрабязнасці ў [`docs/`](docs/):

- [Пачатак працы](docs/getting-started.md)
- [Хэндлеры і фільтры](docs/handlers-and-filters.md)
- [FSM і дыялогі](docs/fsm-and-dialogs.md)
- [Клавіятуры і медыя](docs/keyboards-and-media.md)
- [Мілдвэры](docs/middlewares.md)
- [Запуск бота](docs/running.md)
- [Даведнік API](docs/api-reference.md)

## Заўвагі

- Хэндлеры рэгіструюцца як звычайныя async-замыканні, без макрасаў і атрыбутаў.
- Абнаўленне апрацоўвае першы адпаведны хэндлер.
- Хэндлеры вяртаюць `BotResult<()>`. Памылкі лагуюцца, цыкл працягвае працу.
- На `429` вытрымліваецца `retry_after`. Сеткавыя памылкі паўтараюцца з экспаненцыйнай затрымкай. Астатнія памылкі API вяртаюцца адразу.
- Ключ FSM-стану: `(chat_id, user_id)`.

## Удзел

Гл. [CONTRIBUTING.md](CONTRIBUTING.md). Пра праблемы бяспекі пішыце згодна з [SECURITY.md](SECURITY.md).

## Ліцэнзія

MIT. Гл. [LICENSE](LICENSE).
