# Contributing

Issues and pull requests are welcome.

## Before you start

For larger changes, open an issue first so we can agree on the approach.

Rust 1.75 or newer is required. Before opening a pull request, run:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

## Development setup

```bash
git clone https://github.com/Mustaf1N/TelegramAPI-rust.git
cd TelegramAPI-rust
cargo build
cargo test
```

To run an example, set `BOT_TOKEN` using a token from [@BotFather](https://t.me/BotFather):

```bash
BOT_TOKEN=123456:ABC-DEF cargo run --example echo_bot
```

## Code guidelines

- Keep code self-explanatory and avoid unnecessary comments.
- Handlers are closures and filters implement the `Filter` trait.
- Public functions return `BotResult<T>` and propagate errors. Logging happens in the poller and webhook server.
- Update the files in `docs/` when public behavior changes.
- The core crate depends on `tokio`, `reqwest`, `serde`, `serde_json` and `tracing`. Discuss new dependencies in an issue first.

## Pull requests

1. Branch from `main` and keep each change focused.
2. Run formatting, clippy and tests locally.
3. Describe what changed and how it was tested. A small example or test is helpful for behavior changes.

## Bug reports

Include the crate version, Rust version, a minimal reproduction and relevant logs. Remove bot tokens before posting.
