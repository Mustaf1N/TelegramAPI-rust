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

Фрэймворк для Telegram-ботаў на Rust, які бярэ звыклую форму з aiogram і telebot — дыспетчер, роўтары, фільтры, FSM, мілдвэры, полінг і вэбхукі — і перабірае яе на Tokio з маленькім і хуткім ядром: адзін HTTP-кліент з пулам злучэнняў, адзін дэкодэр JSON-адказаў, паўторы запытаў з улікам `retry_after` ад Telegram і нуль глабальнага стану.

```toml
[dependencies]
telegram-api-rust = "0.1"
```

## Навошта гэта патрэбна

Бот на Rust раней азначаў выбар паміж «паліраваным» фрэймворкам, які хавае занадта шмат, і голым HTTP-кліентам, дзе цыкл абнаўленняў, парсінг каманд і стан дыялогаў пішаш уручную. Гэты крэйт — залатая сярэдзіна:

- **Звыклая структура.** `Bot`, `Dispatcher`, `Router`, фільтры кшталту `command("start")`, станы FSM па чатах — ідэі пераносяцца з aiogram/telebot амаль адзін у адзін.
- **Тыпізацыя ад і да.** Кожны метад Bot API — гэта выклік на Rust з тыпізаваным вынікам (`send_message`, `send_photo`, `answer_inline_query`, ...), а для яшчэ не агорнутых метадаў ёсць `ApiClient::call`.
- **Створаны заставацца хуткім.** Пул злучэнняў з HTTP/2, акуратная распакоўка канверта `{ok, result}` праз `serde_json`, кантэкст на кожнае абнаўленне замест локаў у гарачым шляху і `panic = "abort"` з fat LTO у рэлізным профілі.
- **Ніякай магіі і глабалаў.** Хэндлеры атрымліваюць усё праз адзін `Context`. Клануйце бота, дзяліце дыспетчер, трымайце дзесяць ботаў у адным працэсе — калі трэба.

## Хуткі старт

Стварыце бота праз [@BotFather](https://t.me/BotFather), пакладзіце токен у зменную асяроддзя `BOT_TOKEN` і запусціце:

```rust
use telegram_api::filter::command;
use telegram_api::{Bot, Dispatcher, Router};

#[tokio::main]
async fn main() -> telegram_api::error::BotResult<()> {
    let bot = Bot::new(std::env::var("BOT_TOKEN").expect("BOT_TOKEN is not set"));

    let mut router = Router::new("main");
    router.on_message(command("start"), |ctx| async move {
        ctx.reply("Прывітанне! Напішы што-небудзь — я ўсё паўтару.").await?;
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

Гэта ўжо працуючы бот: `/start` вітаецца, астатняе паўтараецца рэха. Поўная версія з `/help`, `/ping` і лагаваннем ляжыць у [`examples/echo_bot.rs`](examples/echo_bot.rs) — запускаецца праз `cargo run --example echo_bot`.

## Склад

| Частка | Што робіць |
|---|---|
| [`Bot`](https://docs.rs/telegram-api-rust) | Ручка, праз якую хэндлеры ходзяць у API. Валодае кліентам і FSM-сховішчам. |
| [`ApiClient`](https://docs.rs/telegram-api-rust/telegram_api/api/struct.ApiClient.html) | Сыры кліент: усе метады тыпізаваны, multipart-загрузкі, паўторы, свой base URL для лакальнага Bot API сервера. |
| [`Dispatcher`] / [`Router`] | Маршрутызуюць абнаўленні ў хэндлеры. Роўтары кампануюцца, выйграе першае супадзенне, хэндлеры — звычайныя async-замыканні. |
| [`filter`] | Умовы: каманды, glob-шаблоны тэксту, callback data, тыпы чатаў, стан FSM — плюс камбінатары `and` / `or` / `not` і трэйт для сваіх фільтраў. |
| [`fsm`] | Стан дыялогаў па чатах з заменным сховішчам. У памяці — для тэстаў і невялікіх ботаў; рэалізуйце `Storage` для Redis/Postgres. |
| [`middleware`] | Абгортка вакол усіх хэндлераў: лагаванне, тротлінг па карыстальніках, ветлівыя адказы на памылкі або ваша логіка. |
| [`Poller`] / [`serve_webhook`](webhook) | Long polling з бэкофам або HTTP-сервер вэбхукаў — абодва спыняюцца па Ctrl+C. |
| [`keyboards`] | Білдары інлайн- і reply-клавіятур з `.adjust()` для памеру радкоў. |

## Прыклады

| Прыклад | Што паказвае |
|---|---|
| [`echo_bot`](examples/echo_bot.rs) | Каманды, меню каманд, catch-all хэндлер, лагавальная мілдвэра. |
| [`dialog_bot`](examples/dialog_bot.rs) | Сапраўднае FSM-апытанне: станы, захаваныя адказы, інлайн-пацвярджэнне, `/cancel`. |
| [`inline_bot`](examples/inline_bot.rs) | Inline-запыты з адказам артыкуламі-вынікамі. |

## Дакументацыя

Падрабязнасці — у [`docs/`](docs/):

- [Пачатак працы](docs/getting-started.md) — токен, налада праекта, першы запуск.
- [Хэндлеры і фільтры](docs/handlers-and-filters.md) — усе метады рэгістрацыі і фільтры, камбінатары, свае фільтры.
- [FSM і дыялогі](docs/fsm-and-dialogs.md) — станы, «сумкі» дадзеных, сваё сховішча.
- [Клавіятуры і медыя](docs/keyboards-and-media.md) — білдары, загрузкі, рэжымы парсінгу, бяспечнае экранаванне карыстальніцкага тэксту.
- [Мілдвэры](docs/middlewares.md) — што яны бачаць, убудаваныя, свае.
- [Запуск бота](docs/running.md) — полінг супраць вэбхукаў, лакальны Bot API сервер, логі, graceful shutdown.
- [Даведнік API](docs/api-reference.md) — тыпізаваныя метады і запасны `call()`.

У кожнага публічнага элемента ёсць док-каментарыі, таму `cargo doc --open` (або [docs.rs](https://docs.rs/telegram-api-rust)) заўсёды актуальны.

## Нататкі пра дызайн

Некалькі рашэнняў, пра якія варта ведаць, перш чым будаваць паверх гэтага:

- **Хэндлеры — гэта замыка́нні.** `router.on_message(command("start"), |ctx| async move { ... })`. Ніякіх макрасаў, derive і атрыбутаў рэгістрацыі — калі кампілюецца, значыць працуе.
- **Выйгрывае першае супадзенне.** Роўтары правяраюцца ў парадку ўключэння, хэндлеры — у парадку рэгістрацыі. Спецыфічныя фільтры ставіце раней, catch-all — апошнім.
- **Памылкі — гэта значэнні.** Хэндлеры вяртаюць `BotResult<()>`; полер лагавае ўпалы хэндлер і едзе далей, вэбхук адказвае 200 (Telegram паўтарае запыты на не-2xx, што рэдка менавіта тое, што трэба).
- **Паўторы паважаюць Telegram.** `429` чакае `retry_after`; сеткавыя памылкі ад’язджаюць экспаненцыйна; астатнія памылкі API вяртаюцца адразу — Telegram перадумае рэдка.
- **Ключ FSM — гэта `(chat_id, user_id)`.** Дыялогі ў розных чатах не сутыкаюцца, а адзін карыстальнік можа весці два дыялогі адразу.

## Удзел у праекце

Issues і pull request'ы вітаюцца — пра наладку глядзіце [CONTRIBUTING.md](CONTRIBUTING.md) (`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` павінны праходзіць). Пра праблемы бяспекі пішыце па [SECURITY.md](SECURITY.md) — не адкрывайце публічныя issue для такіх рэчаў.

## Ліцэнзія

MIT. Рабіце што хочаце, проста захавайце паведамленне. Глядзіце [LICENSE](LICENSE).
