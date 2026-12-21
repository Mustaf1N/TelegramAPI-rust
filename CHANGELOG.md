# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-20

First release.

### Added

- `ApiClient` with typed Bot API methods (messages, media, inline queries, chats, files, command menu, payments and forum topics), multipart uploads, `call()`, custom base URL and retries that respect `retry_after`.
- `Bot` with `get_me` username caching for `/command@BotName` matching.
- `Dispatcher` and `Router` with handlers registered as async closures. First matching handler wins.
- Filters for commands, text globs, exact text, substrings, callback data, FSM state, chat types, media and users, with `and` / `or` / `not` combinators and a `Filter` trait.
- FSM storage per `(chat_id, user_id)` with the `Storage` trait and in-memory implementation.
- `logging()`, `throttle()` and `error_reply()` middlewares.
- Long polling with backoff and Ctrl+C shutdown, plus a small webhook server with optional secret token check.
- Inline and reply keyboard builders and typed parameter builders for common Bot API methods.
- Examples: `echo_bot`, `dialog_bot` and `inline_bot`.
- Documentation in `docs/` and README files in English, Russian and Belarusian.

[Unreleased]: https://github.com/Mustaf1N/TelegramAPI-rust/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Mustaf1N/TelegramAPI-rust/releases/tag/v0.1.0
