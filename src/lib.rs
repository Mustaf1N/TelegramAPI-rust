//! A fast async Telegram Bot API framework for Rust.
//!
//! The shape you know from aiogram/telebot — bot, dispatcher, routers,
//! filters, FSM, middlewares, polling and webhooks — on Tokio, with a
//! small core: one pooled HTTP client, retries that honour Telegram's
//! `retry_after`, and no global state.
//!
//! ```no_run
//! use telegram_api::filter::command;
//! use telegram_api::{Bot, Dispatcher, Router};
//!
//! #[tokio::main]
//! async fn main() -> telegram_api::error::BotResult<()> {
//!     let bot = Bot::new(std::env::var("BOT_TOKEN").expect("BOT_TOKEN is not set"));
//!     let mut router = Router::new("main");
//!     router.on_message(command("start"), |ctx| async move {
//!         ctx.reply("Hello! Send me anything and I will echo it back.").await?;
//!         Ok(())
//!     });
//!     router.on_any_message(|ctx| async move {
//!         if let Some(text) = ctx.text().map(|t| t.to_string()) {
//!             ctx.reply(format!("You said: {text}")).await?;
//!         }
//!         Ok(())
//!     });
//!     let mut dispatcher = Dispatcher::new(bot);
//!     dispatcher.include_router(router);
//!     dispatcher.start_polling().await
//! }
//! ```
//!
//! Main pieces: [`Bot`] + [`ApiClient`] for API calls, [`Dispatcher`] /
//! [`Router`] for routing, [`filter`] for conditions, [`fsm`] for dialog
//! state, [`middleware`] for cross-cutting wrappers, [`polling::Poller`]
//! or [`webhook::serve_webhook`] for receiving updates.

pub mod api;
pub mod bot;
pub mod context;
pub mod dispatcher;
pub mod error;
pub mod filter;
pub mod fsm;
pub mod keyboards;
pub mod middleware;
pub mod params;
pub mod polling;
pub mod types;
pub mod utils;
pub mod webhook;

pub use api::{ApiClient, MessageOrBool, DEFAULT_BASE_URL};
pub use bot::Bot;
pub use context::Context;
pub use dispatcher::{Dispatcher, HandlerFn, Router, UpdateKind};
pub use error::{BotError, BotResult};
pub use filter::{
    any_state, callback_data, chat_type, command, commands, contains, filter_fn, from_user,
    group_chat, has_media, has_photo, private_chat, state_is, text, text_equals, Filter, FilterExt,
    FnFilter,
};
pub use fsm::{FsmContext, MemoryStorage, State, Storage, StorageKey};
pub use keyboards::{
    contact_button, inline_button, location_button, url_button, InlineKeyboardBuilder,
    ReplyKeyboardBuilder,
};
pub use middleware::{error_reply, logging, throttle, throttle_with_message, Middleware};
pub use params::{
    AnswerInlineQueryParams, EditMessageTextParams, ReplyMarkup, SendAnimationParams,
    SendAudioParams, SendDocumentParams, SendInvoiceParams, SendMessageParams, SendPhotoParams,
    SendPollParams, SendVideoParams, SendVoiceParams,
};
pub use polling::Poller;
pub use types::*;
pub use utils::{
    escape_html, escape_markdown_v2, glob_match, parse_command, truncate, BoxFuture, ParsedCommand,
};
pub use webhook::{serve_webhook, WebhookConfig};
