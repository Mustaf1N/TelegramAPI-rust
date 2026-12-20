# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-20

The first release: the complete engine, from the ground up.

### Added

- `ApiClient` — typed wrappers for the Bot API (messages, media, inline queries, chats, files, command menu, payments, forum topics), multipart uploads from raw bytes, `call()` escape hatch, custom base URL for local Bot API servers, retries honouring Telegram's `retry_after` with exponential backoff on network errors.
- `Bot`, with `get_me` username caching used for `/command@BotName` matching.
- `Dispatcher` and composable `Router`s with registration methods for every update kind; handlers are plain async closures receiving a `Context`, first match wins.
- Filters: commands, text globs, exact text, substring, callback-data prefixes, FSM states, chat types, media presence, specific users — with `.and()` / `.or()` / `.not()` combinators and a `Filter` trait for custom conditions.
- FSM support: per-`(chat_id, user_id)` dialog state with a pluggable `Storage` trait and an in-memory implementation.
- Middlewares: `logging()`, `throttle()`, `error_reply()` — plain closure middlewares you wrap with `Arc::new`.
- Transports: long polling (`Poller`) with backoff and graceful Ctrl+C shutdown; a dependency-free webhook server (`serve_webhook`) with optional secret-token verification.
- Inline and reply keyboard builders with `.adjust()` row sizing; typed params builders for `sendMessage`, polls, invoices and friends.
- Examples: `echo_bot`, `dialog_bot` (FSM survey), `inline_bot`.
- Documentation in `docs/` (getting started, handlers & filters, FSM, keyboards & media, middlewares, running, API reference) and README mirrors in English, Russian and Belarusian.

[Unreleased]: https://github.com/Mustaf1N/TelegramAPI-rust/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Mustaf1N/TelegramAPI-rust/releases/tag/v0.1.0
