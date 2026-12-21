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

Асинхронный фреймворк для Telegram Bot API на Rust поверх Tokio. Внутри есть бот, диспетчер, роутеры, фильтры, FSM-хранилище, мидлвари, long polling и небольшой вебхук-сервер. HTTP-клиент переиспользует соединения, ошибки API типизированы, а повторы учитывают `retry_after`.

```toml
[dependencies]
telegram-api-rust = "0.1"
```

## Быстрый старт

Создайте бота через [@BotFather](https://t.me/BotFather), задайте `BOT_TOKEN` и запустите:

```rust
use telegram_api::filter::command;
use telegram_api::{Bot, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    let bot = Bot::new(std::env::var("BOT_TOKEN").expect("BOT_TOKEN is not set"));

    let mut router = Router::new("main");
    router.on_message(command("start"), |ctx| async move {
        ctx.reply("Привет! Напиши что-нибудь, и я всё повторю.").await?;
        Ok(())
    });
    router.on_any_message(|ctx| async move {
        if let Some(text) = ctx.text().map(|t| t.to_string()) {
            ctx.reply(format!("Ты написал: {text}")).await?;
        }
        Ok(())
    });

    let mut dispatcher = Dispatcher::new(bot);
    dispatcher.include_router(router);
    dispatcher.start_polling().await
}
```

Полный пример с `/help`, `/ping` и логированием лежит в [`examples/echo_bot.rs`](examples/echo_bot.rs). Запуск: `cargo run --example echo_bot`.

## Состав

| Часть | Назначение |
|---|---|
| `Bot` | Клиент, с которым работают хендлеры. Хранит API-клиент и FSM-хранилище. |
| `ApiClient` | Типизированный клиент Bot API: multipart-загрузки, повторы, свой base URL. |
| `Dispatcher` / `Router` | Маршрутизация обновлений. Роутеры проверяются по порядку, выигрывает первое совпадение. |
| `filter` | Фильтры команд, текста, callback data, типа чата и состояния FSM, а также `and` / `or` / `not`. |
| `fsm` | Состояние диалога на чат: трейт `Storage` и хранилище в памяти. |
| `middleware` | Логирование, троттлинг, ответ на ошибку и свои обёртки. |
| `Poller` / `serve_webhook` | Long polling с бэкоффом или HTTP-сервер для вебхуков. Оба останавливаются по Ctrl+C. |
| `keyboards` | Сборка inline- и reply-клавиатур. |

## Примеры

| Пример | Что показывает |
|---|---|
| [`echo_bot`](examples/echo_bot.rs) | Команды, меню команд, catch-all хендлер и логирование. |
| [`dialog_bot`](examples/dialog_bot.rs) | FSM-опрос: состояния, ответы, inline-кнопки и `/cancel`. |
| [`inline_bot`](examples/inline_bot.rs) | Inline-запросы с ответами-статьями. |

## Документация

Подробности в [`docs/`](docs/):

- [Начало работы](docs/getting-started.md)
- [Хендлеры и фильтры](docs/handlers-and-filters.md)
- [FSM и диалоги](docs/fsm-and-dialogs.md)
- [Клавиатуры и медиа](docs/keyboards-and-media.md)
- [Мидлвари](docs/middlewares.md)
- [Запуск бота](docs/running.md)
- [Справочник API](docs/api-reference.md)

## Заметки

- Хендлеры регистрируются как обычные async-замыкания, без макросов и атрибутов.
- Обновление обрабатывает первый подходящий хендлер.
- Хендлеры возвращают `BotResult<()>`. Ошибки логируются, цикл продолжает работу.
- На `429` выдерживается `retry_after`. Сетевые ошибки повторяются с экспоненциальной задержкой. Остальные ошибки API возвращаются сразу.
- Ключ FSM-состояния: `(chat_id, user_id)`.

## Участие

См. [CONTRIBUTING.md](CONTRIBUTING.md). О проблемах безопасности пишите по [SECURITY.md](SECURITY.md).

## Лицензия

MIT. См. [LICENSE](LICENSE).
