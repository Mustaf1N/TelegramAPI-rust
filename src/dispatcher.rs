use crate::bot::Bot;
use crate::context::Context;
use crate::error::BotResult;
use crate::filter::Filter;
use crate::fsm::{FsmContext, StorageKey};
use crate::middleware::Middleware;
use crate::types::Update;
use crate::utils::{parse_command, BoxFuture};
use std::future::Future;
use std::sync::Arc;

/// A handler: takes the context, returns a future that runs it.
/// Registration takes plain closures, e.g.
/// `|ctx| async move { ctx.reply("hi").await?; Ok(()) }`.
pub type HandlerFn = Arc<dyn Fn(Context) -> BoxFuture<'static, BotResult<()>> + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateKind {
    Message,
    EditedMessage,
    ChannelPost,
    EditedChannelPost,
    CallbackQuery,
    InlineQuery,
    ChosenInlineResult,
    MyChatMember,
    ChatMember,
    ChatJoinRequest,
    Poll,
    PollAnswer,
    ChatBoost,
}

impl UpdateKind {
    /// Name in Telegram's `allowed_updates` lists.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Message => "message",
            Self::EditedMessage => "edited_message",
            Self::ChannelPost => "channel_post",
            Self::EditedChannelPost => "edited_channel_post",
            Self::CallbackQuery => "callback_query",
            Self::InlineQuery => "inline_query",
            Self::ChosenInlineResult => "chosen_inline_result",
            Self::MyChatMember => "my_chat_member",
            Self::ChatMember => "chat_member",
            Self::ChatJoinRequest => "chat_join_request",
            Self::Poll => "poll",
            Self::PollAnswer => "poll_answer",
            Self::ChatBoost => "chat_boost",
        }
    }

    pub fn from_update(update: &Update) -> Option<Self> {
        if update.message.is_some() {
            Some(Self::Message)
        } else if update.edited_message.is_some() {
            Some(Self::EditedMessage)
        } else if update.channel_post.is_some() {
            Some(Self::ChannelPost)
        } else if update.edited_channel_post.is_some() {
            Some(Self::EditedChannelPost)
        } else if update.callback_query.is_some() {
            Some(Self::CallbackQuery)
        } else if update.inline_query.is_some() {
            Some(Self::InlineQuery)
        } else if update.chosen_inline_result.is_some() {
            Some(Self::ChosenInlineResult)
        } else if update.my_chat_member.is_some() {
            Some(Self::MyChatMember)
        } else if update.chat_member.is_some() {
            Some(Self::ChatMember)
        } else if update.chat_join_request.is_some() {
            Some(Self::ChatJoinRequest)
        } else if update.poll.is_some() {
            Some(Self::Poll)
        } else if update.poll_answer.is_some() {
            Some(Self::PollAnswer)
        } else if update.chat_boost.is_some() {
            Some(Self::ChatBoost)
        } else {
            None
        }
    }

    pub fn all() -> Vec<Self> {
        vec![
            Self::Message,
            Self::EditedMessage,
            Self::ChannelPost,
            Self::EditedChannelPost,
            Self::CallbackQuery,
            Self::InlineQuery,
            Self::ChosenInlineResult,
            Self::MyChatMember,
            Self::ChatMember,
            Self::ChatJoinRequest,
            Self::Poll,
            Self::PollAnswer,
            Self::ChatBoost,
        ]
    }
}

struct Entry {
    kind: UpdateKind,
    filters: Vec<Box<dyn Filter>>,
    handler: HandlerFn,
}

/// A named bundle of handlers with its own middleware stack.
/// Routers are tried in inclusion order; first match wins.
pub struct Router {
    name: String,
    handlers: Vec<Entry>,
    middlewares: Vec<Middleware>,
}

impl Router {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            handlers: Vec::new(),
            middlewares: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Wraps every handler of this router.
    pub fn middleware(&mut self, mw: Middleware) -> &mut Self {
        self.middlewares.push(mw);
        self
    }

    /// Low-level registration: kind + filters + handler.
    pub fn on(
        &mut self,
        kind: UpdateKind,
        filters: Vec<Box<dyn Filter>>,
        handler: HandlerFn,
    ) -> &mut Self {
        self.handlers.push(Entry {
            kind,
            filters,
            handler,
        });
        self
    }

    pub fn on_message<F, Fut, H>(&mut self, filter: F, handler: H) -> &mut Self
    where
        F: Filter + 'static,
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(
            UpdateKind::Message,
            vec![Box::new(filter)],
            into_handler(handler),
        )
    }

    /// Catch-all message handler. Put specific filters first.
    pub fn on_any_message<Fut, H>(&mut self, handler: H) -> &mut Self
    where
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(UpdateKind::Message, Vec::new(), into_handler(handler))
    }

    pub fn on_edited_message<F, Fut, H>(&mut self, filter: F, handler: H) -> &mut Self
    where
        F: Filter + 'static,
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(
            UpdateKind::EditedMessage,
            vec![Box::new(filter)],
            into_handler(handler),
        )
    }

    pub fn on_channel_post<F, Fut, H>(&mut self, filter: F, handler: H) -> &mut Self
    where
        F: Filter + 'static,
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(
            UpdateKind::ChannelPost,
            vec![Box::new(filter)],
            into_handler(handler),
        )
    }

    pub fn on_callback_query<F, Fut, H>(&mut self, filter: F, handler: H) -> &mut Self
    where
        F: Filter + 'static,
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(
            UpdateKind::CallbackQuery,
            vec![Box::new(filter)],
            into_handler(handler),
        )
    }

    pub fn on_any_callback_query<Fut, H>(&mut self, handler: H) -> &mut Self
    where
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(UpdateKind::CallbackQuery, Vec::new(), into_handler(handler))
    }

    pub fn on_inline_query<Fut, H>(&mut self, handler: H) -> &mut Self
    where
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(UpdateKind::InlineQuery, Vec::new(), into_handler(handler))
    }

    pub fn on_chosen_inline_result<Fut, H>(&mut self, handler: H) -> &mut Self
    where
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(
            UpdateKind::ChosenInlineResult,
            Vec::new(),
            into_handler(handler),
        )
    }

    pub fn on_my_chat_member<F, Fut, H>(&mut self, filter: F, handler: H) -> &mut Self
    where
        F: Filter + 'static,
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(
            UpdateKind::MyChatMember,
            vec![Box::new(filter)],
            into_handler(handler),
        )
    }

    pub fn on_chat_member<F, Fut, H>(&mut self, filter: F, handler: H) -> &mut Self
    where
        F: Filter + 'static,
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(
            UpdateKind::ChatMember,
            vec![Box::new(filter)],
            into_handler(handler),
        )
    }

    pub fn on_chat_join_request<F, Fut, H>(&mut self, filter: F, handler: H) -> &mut Self
    where
        F: Filter + 'static,
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(
            UpdateKind::ChatJoinRequest,
            vec![Box::new(filter)],
            into_handler(handler),
        )
    }

    pub fn on_poll<Fut, H>(&mut self, handler: H) -> &mut Self
    where
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(UpdateKind::Poll, Vec::new(), into_handler(handler))
    }

    pub fn on_poll_answer<Fut, H>(&mut self, handler: H) -> &mut Self
    where
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(UpdateKind::PollAnswer, Vec::new(), into_handler(handler))
    }

    pub fn on_chat_boost<Fut, H>(&mut self, handler: H) -> &mut Self
    where
        H: Fn(Context) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = BotResult<()>> + Send + 'static,
    {
        self.on(UpdateKind::ChatBoost, Vec::new(), into_handler(handler))
    }
}

fn into_handler<F, Fut>(handler: F) -> HandlerFn
where
    F: Fn(Context) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = BotResult<()>> + Send + 'static,
{
    Arc::new(move |ctx: Context| Box::pin(handler(ctx)))
}

fn wrap(mw: Middleware, next: HandlerFn) -> HandlerFn {
    Arc::new(move |ctx: Context| mw(ctx.clone(), next.clone()))
}

/// Owns the bot and routes updates: routers in order, handlers in
/// registration order, global middleware around router middleware.
pub struct Dispatcher {
    bot: Bot,
    routers: Vec<Router>,
    middlewares: Vec<Middleware>,
}

impl Dispatcher {
    pub fn new(bot: Bot) -> Self {
        Self {
            bot,
            routers: Vec::new(),
            middlewares: Vec::new(),
        }
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }

    pub fn include_router(&mut self, router: Router) -> &mut Self {
        self.routers.push(router);
        self
    }

    /// Global middleware: wraps every handler in every router.
    pub fn middleware(&mut self, mw: Middleware) -> &mut Self {
        self.middlewares.push(mw);
        self
    }

    /// Run one update through the routers. `true` if a handler matched.
    /// Handler errors propagate; the poller logs them and moves on.
    pub async fn feed_update(&self, update: Update) -> BotResult<bool> {
        let Some(kind) = UpdateKind::from_update(&update) else {
            return Ok(false);
        };
        let (chat_id, user_id) = chat_and_user(&update);
        let fsm = FsmContext::new(self.bot.storage(), StorageKey::new(chat_id, user_id));
        let command = update
            .message
            .as_ref()
            .and_then(|m| m.text.as_deref())
            .and_then(|text| parse_command(text, self.bot.username().as_deref()));
        let ctx = Context::new(update, self.bot.clone(), fsm, command);

        for router in &self.routers {
            for entry in &router.handlers {
                if entry.kind != kind {
                    continue;
                }
                let mut matches = true;
                for filter in &entry.filters {
                    if !filter.check(&ctx).await? {
                        matches = false;
                        break;
                    }
                }
                if !matches {
                    continue;
                }
                let mut handler = entry.handler.clone();
                for mw in router.middlewares.iter().rev() {
                    handler = wrap(mw.clone(), handler);
                }
                for mw in self.middlewares.iter().rev() {
                    handler = wrap(mw.clone(), handler);
                }
                handler(ctx).await?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Long polling with default settings. See `Poller` for options.
    pub async fn start_polling(self) -> BotResult<()> {
        crate::polling::Poller::new(self).run().await
    }
}

/// Best-effort (chat_id, user_id) for FSM keying; 0 where Telegram
/// provides none (inline queries have no chat).
fn chat_and_user(update: &Update) -> (i64, i64) {
    let message = update
        .message
        .as_ref()
        .or_else(|| update.edited_message.as_ref())
        .or_else(|| update.channel_post.as_ref())
        .or_else(|| update.edited_channel_post.as_ref());
    if let Some(message) = message {
        let user_id = message.from.as_ref().map(|u| u.id).unwrap_or(0);
        return (message.chat.id, user_id);
    }
    if let Some(query) = &update.callback_query {
        let user_id = query.from.as_ref().map(|u| u.id).unwrap_or(0);
        let chat_id = query.message.as_ref().map(|m| m.chat.id).unwrap_or(user_id);
        return (chat_id, user_id);
    }
    if let Some(query) = &update.inline_query {
        return (0, query.from.id);
    }
    if let Some(chosen) = &update.chosen_inline_result {
        return (0, chosen.from.id);
    }
    if let Some(u) = &update.chat_member {
        return (u.chat.id, u.from.id);
    }
    if let Some(u) = &update.my_chat_member {
        return (u.chat.id, u.from.id);
    }
    if let Some(r) = &update.chat_join_request {
        return (r.chat.id, r.from.id);
    }
    if let Some(a) = &update.poll_answer {
        let user_id = a.user.as_ref().map(|u| u.id).unwrap_or(0);
        let chat_id = a.voter_chat.as_ref().map(|c| c.id).unwrap_or(0);
        return (chat_id, user_id);
    }
    if let Some(b) = &update.chat_boost {
        return (b.chat.id, 0);
    }
    (0, 0)
}
