# Contributing

Thanks for stopping by. The project is young, so contributions of all sizes are welcome — bug reports, docs fixes, new filters, wrapped API methods that are still missing.

## Before you start

- For anything bigger than a typo fix, please open an issue first. It saves us both a round of "actually, we decided to structure routers differently" later.
- Rust 1.75+ is required (`rust-toolchain.toml` pins stable for contributors). CI runs `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test`; all three must pass.

## Development setup

```bash
git clone https://github.com/Mustaf1N/TelegramAPI-rust.git
cd TelegramAPI-rust
cargo build
cargo test
```

To try the examples you need a bot token from [@BotFather](https://t.me/BotFather):

```bash
BOT_TOKEN=123456:ABC-DEF cargo run --example echo_bot
```

## Ground rules that keep the codebase coherent

- **No comments in code.** Doc comments on public items are welcome and encouraged (they feed docs.rs); plain `//` explanations inside function bodies are not the house style — if code needs a paragraph to explain itself, restructure the code until it does not.
- **Handlers are closures, filters are traits.** New surface area should fit that shape rather than adding macros or attributes.
- **Failures propagate.** Public functions return `BotResult<T>`; do not swallow errors silently. Logging belongs at transport boundaries (poller, webhook), not inside the API client.
- **Docs travel with code.** A new filter, middleware or method deserves a table row in `docs/` and doc comments. If you add an example, make sure `cargo clippy --all-targets` still passes.
- **Keep dependencies boring.** The core intentionally depends only on `tokio`, `reqwest`, `serde`, `serde_json` and `tracing`. Propose additions in an issue first.

## Pull requests

Small, focused PRs land fastest. Please:

1. Branch from `main`, keep the diff reviewable.
2. Run `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test` locally.
3. Describe what changed and how you tested it. For behaviour changes, a tiny example bot or a unit test beats a paragraph of prose.

## Reporting bugs

Use the bug report template. The most useful reports include the crate version, the Rust version, a minimal reproduction (ideally a small `main.rs`), and the part of the log around the failure. Please do not paste your bot token into issues — ever.
