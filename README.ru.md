<div align="center">

![TelegramAPI-rust](assets/banner.png)

# TelegramAPI-rust

[![crates.io](https://img.shields.io/crates/v/telegram-api-rust?style=flat-square)](https://crates.io/crates/telegram-api-rust)
[![docs.rs](https://img.shields.io/docsrs/telegram-api-rust?style=flat-square)](https://docs.rs/telegram-api-rust)
[![CI](https://img.shields.io/github/actions/workflow/status/Mustaf1N/TelegramAPI-rust/ci.yml?style=flat-square)](https://github.com/Mustaf1N/TelegramAPI-rust/actions)
[![MSRV](https://img.shields.io/badge/MSRV-1.75-blue?style=flat-square)](https://www.rust-lang.org/tools/install)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow?style=flat-square)](LICENSE)

[English](README.md) · [Русский](README.ru.md) · [Беларуская](README.be.md)

</div>

Фреймворк для Telegram-ботов на Rust, который берёт привычную форму из aiogram и telebot — диспетчер, роутеры, фильтры, FSM, мидлвари, поллинг и вебхуки — и пересобирает её на Tokio с маленьким и быстрым ядром: один HTTP-клиент с пулом соединений, один декодер JSON-ответов, повторы запросов с учётом `retry_after` от Telegram и ноль глобального состояния.

```toml
[dependencies]
telegram-api-rust = "0.1"
```

## Зачем это нужно

Бот на Rust раньше означал выбор между «полированным» фреймворком, который прячет слишком много, и голым HTTP-клиентом, где цикл обновлений, парсинг команд и состояние диалогов пишешь руками. Этот крейт — золотая середина:

- **Привычная структура.** `Bot`, `Dispatcher`, `Router`, фильтры вида `command("start")`, состояния FSM по чатам — идеи переносятся из aiogram/telebot почти один в один.
- **Типизация от и до.** Каждый метод Bot API — это вызов на Rust с типизированным результатом (`send_message`, `send_photo`, `answer_inline_query`, ...), а для ещё не обёрнутых методов есть `ApiClient::call`.
- **Создан оставаться быстрым.** Пул соединений с HTTP/2, аккуратная распаковка конверта `{ok, result}` через `serde_json`, контекст на каждое обновление вместо локов в горячем пути и `panic = "abort"` с fat LTO в релизном профиле.
- **Никакой магии и глобалов.** Хендлеры получают всё через один `Context`. Клонируйте бота, делите диспетчер, держите десять ботов в одном процессе — если надо.

## Быстрый старт

Создайте бота через [@BotFather](https://t.me/BotFather), положите токен в переменную окружения `BOT_TOKEN` и запустите:

```rust
use telegram_api::filter::command;
use telegram_api::{Bot, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    let bot = Bot::new(std::env::var("BOT_TOKEN").expect("BOT_TOKEN is not set"));

    let mut router = Router::new("main");
    router.on_message(command("start"), |ctx| async move {
        ctx.reply("Привет! Напиши что-нибудь — я всё повторю.").await?;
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

Это уже рабочий бот: `/start` здоровается, остальное повторяется эхом. Полная версия с `/help`, `/ping` и логированием лежит в [`examples/echo_bot.rs`](examples/echo_bot.rs) — запускается через `cargo run --example echo_bot`.

## Состав

| Часть | Что делает |
|---|---|
| [`Bot`](https://docs.rs/telegram-api-rust) | Ручка, через которую хендлеры ходят в API. Владеет клиентом и FSM-хранилищем. |
| [`ApiClient`](https://docs.rs/telegram-api-rust/telegram_api/api/struct.ApiClient.html) | Сырой клиент: все методы типизированы, multipart-загрузки, повторы, свой base URL для локального Bot API сервера. |
| [`Dispatcher`] / [`Router`] | Маршрутизируют обновления в хендлеры. Роутеры компонуются, выигрывает первое совпадение, хендлеры — обычные async-замыкания. |
| [`filter`] | Условия: команды, glob-шаблоны текста, callback data, типы чатов, состояние FSM — плюс комбинаторы `and` / `or` / `not` и трейт для своих фильтров. |
| [`fsm`] | Состояние диалогов по чатам с заменяемым хранилищем. В памяти — для тестов и небольших ботов; реализуйте `Storage` для Redis/Postgres. |
| [`middleware`] | Обёртка вокруг всех хендлеров: логирование, троттлинг по пользователям, дружелюбные ответы на ошибки или ваша логика. |
| [`Poller`] / [`serve_webhook`](webhook) | Long polling с бэкоффом или HTTP-сервер вебхуков — оба останавливаются по Ctrl+C. |
| [`keyboards`] | Билдеры инлайн- и reply-клавиатур с `.adjust()` для размера строк. |

## Примеры

| Пример | Что показывает |
|---|---|
| [`echo_bot`](examples/echo_bot.rs) | Команды, меню команд, catch-all хендлер, логирующая мидлварь. |
| [`dialog_bot`](examples/dialog_bot.rs) | Настоящий FSM-опрос: состояния, сохранённые ответы, инлайн-подтверждение, `/cancel`. |
| [`inline_bot`](examples/inline_bot.rs) | Inline-запросы с ответом статьями-результатами. |

## Документация

Подробности — в [`docs/`](docs/):

- [Начало работы](docs/getting-started.md) — токен, настройка проекта, первый запуск.
- [Хендлеры и фильтры](docs/handlers-and-filters.md) — все методы регистрации и фильтры, комбинаторы, свои фильтры.
- [FSM и диалоги](docs/fsm-and-dialogs.md) — состояния, «сумки» данных, своё хранилище.
- [Клавиатуры и медиа](docs/keyboards-and-media.md) — билдеры, загрузки, режимы парсинга, безопасное экранирование пользовательского текста.
- [Мидлвари](docs/middlewares.md) — что они видят, встроенные, свои.
- [Запуск бота](docs/running.md) — поллинг против вебхуков, локальный Bot API сервер, логи, graceful shutdown.
- [Справочник API](docs/api-reference.md) — типизированные методы и запасной `call()`.

У каждого публичного элемента есть док-комментарии, так что `cargo doc --open` (или [docs.rs](https://docs.rs/telegram-api-rust)) всегда актуальны.

## Заметки о дизайне

Пара решений, о которых стоит знать до того, как строить поверх этого:

- **Хендлеры — это замыкания.** `router.on_message(command("start"), |ctx| async move { ... })`. Никаких макросов, derive и атрибутов регистрации — если компилируется, оно работает.
- **Выигрывает первое совпадение.** Роутеры проверяются в порядке включения, хендлеры — в порядке регистрации. Специфичные фильтры ставьте раньше, catch-all — последним.
- **Ошибки — это значения.** Хендлеры возвращают `BotResult<()>`; поллер логирует упавший хендлер и едет дальше, вебхук отвечает 200 (Telegram повторяет запросы на не-2xx, что редко именно то, что нужно).
- **Повторы уважают Telegram.** `429` ждёт `retry_after`; сетевые ошибки отъезжают экспоненциально; остальные ошибки API возвращаются сразу — Telegram передумает редко.
- **Ключ FSM — это `(chat_id, user_id)`.** Диалоги в разных чатах не сталкиваются, а один пользователь может вести два диалога сразу.

## Участие в проекте

Issues и pull request'ы приветствуются — про настройку см. [CONTRIBUTING.md](CONTRIBUTING.md) (`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` должны проходить). О проблемах безопасности пишите по [SECURITY.md](SECURITY.md) — не открывайте публичные issue для таких вещей.

## Лицензия

MIT. Делайте что хотите, просто сохраните уведомление. См. [LICENSE](LICENSE).
