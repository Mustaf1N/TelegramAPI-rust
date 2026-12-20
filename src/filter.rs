use crate::context::Context;
use crate::error::BotResult;
use crate::types::Message;
use crate::utils::{glob_match, BoxFuture};
use std::sync::Arc;

pub trait Filter: Send + Sync {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>>;
}

impl<T: Filter + ?Sized> Filter for Box<T> {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        self.as_ref().check(ctx)
    }
}

impl<T: Filter + ?Sized> Filter for Arc<T> {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        self.as_ref().check(ctx)
    }
}

pub trait FilterExt: Filter + 'static {
    fn and<F: Filter + 'static>(self, other: F) -> Box<dyn Filter>
    where
        Self: Sized,
    {
        Box::new(AndFilter {
            a: Box::new(self),
            b: Box::new(other),
        })
    }

    fn or<F: Filter + 'static>(self, other: F) -> Box<dyn Filter>
    where
        Self: Sized,
    {
        Box::new(OrFilter {
            a: Box::new(self),
            b: Box::new(other),
        })
    }

    fn not(self) -> Box<dyn Filter>
    where
        Self: Sized,
    {
        Box::new(NotFilter {
            inner: Box::new(self),
        })
    }
}

impl<T: Filter + 'static> FilterExt for T {}

pub struct AndFilter {
    pub a: Box<dyn Filter>,
    pub b: Box<dyn Filter>,
}

impl Filter for AndFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            if !self.a.check(ctx).await? {
                return Ok(false);
            }
            self.b.check(ctx).await
        })
    }
}

pub struct OrFilter {
    pub a: Box<dyn Filter>,
    pub b: Box<dyn Filter>,
}

impl Filter for OrFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            if self.a.check(ctx).await? {
                return Ok(true);
            }
            self.b.check(ctx).await
        })
    }
}

pub struct NotFilter {
    pub inner: Box<dyn Filter>,
}

impl Filter for NotFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move { Ok(!self.inner.check(ctx).await?) })
    }
}

pub struct FnFilter<F>
where
    F: Fn(&Context) -> BoxFuture<'_, BotResult<bool>> + Send + Sync,
{
    func: F,
}

impl<F> Filter for FnFilter<F>
where
    F: Fn(&Context) -> BoxFuture<'_, BotResult<bool>> + Send + Sync,
{
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        (self.func)(ctx)
    }
}

pub fn filter_fn<F>(func: F) -> FnFilter<F>
where
    F: Fn(&Context) -> BoxFuture<'_, BotResult<bool>> + Send + Sync,
{
    FnFilter { func }
}

#[derive(Debug, Clone)]
pub struct CommandFilter {
    pub names: Vec<String>,
}

impl CommandFilter {
    pub fn new(names: &[&str]) -> Self {
        Self {
            names: names.iter().map(|name| name.to_lowercase()).collect(),
        }
    }
}

impl Filter for CommandFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            Ok(match &ctx.command {
                Some(parsed) => self.names.iter().any(|name| name == &parsed.name),
                None => false,
            })
        })
    }
}

pub fn command(name: &str) -> CommandFilter {
    CommandFilter::new(&[name])
}

pub fn commands(names: &[&str]) -> CommandFilter {
    CommandFilter::new(names)
}

#[derive(Debug, Clone)]
pub struct TextFilter {
    pub pattern: String,
}

impl Filter for TextFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            Ok(match ctx.text() {
                Some(text) => glob_match(&self.pattern, text),
                None => false,
            })
        })
    }
}

pub fn text(pattern: &str) -> TextFilter {
    TextFilter {
        pattern: pattern.to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct TextEqualsFilter {
    pub value: String,
}

impl Filter for TextEqualsFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move { Ok(ctx.text() == Some(self.value.as_str())) })
    }
}

pub fn text_equals(value: &str) -> TextEqualsFilter {
    TextEqualsFilter {
        value: value.to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct ContainsFilter {
    pub needle: String,
}

impl Filter for ContainsFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            Ok(match ctx.text() {
                Some(text) => text.contains(&self.needle),
                None => false,
            })
        })
    }
}

pub fn contains(needle: &str) -> ContainsFilter {
    ContainsFilter {
        needle: needle.to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct CallbackDataFilter {
    pub prefix: String,
}

impl Filter for CallbackDataFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            Ok(
                match ctx.callback_query().and_then(|query| query.data.as_deref()) {
                    Some(data) => data.starts_with(&self.prefix),
                    None => false,
                },
            )
        })
    }
}

pub fn callback_data(prefix: &str) -> CallbackDataFilter {
    CallbackDataFilter {
        prefix: prefix.to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct StateFilter {
    pub states: Vec<Option<String>>,
}

impl Filter for StateFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            let current = ctx.fsm.get_state().await?;
            Ok(self.states.iter().any(|state| state == &current))
        })
    }
}

pub fn state_is(states: &[&str]) -> StateFilter {
    StateFilter {
        states: states.iter().map(|state| Some(state.to_string())).collect(),
    }
}

pub fn any_state() -> StateFilter {
    StateFilter { states: vec![None] }
}

#[derive(Debug, Clone)]
pub struct ChatTypeFilter {
    pub kinds: Vec<String>,
}

impl Filter for ChatTypeFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            let chat_type = ctx
                .message()
                .map(|message| message.chat.chat_type.as_str())
                .or_else(|| {
                    ctx.callback_query()
                        .and_then(|q| q.message.as_ref())
                        .map(|m| m.chat.chat_type.as_str())
                });
            Ok(match chat_type {
                Some(kind) => self.kinds.iter().any(|expected| expected == kind),
                None => false,
            })
        })
    }
}

pub fn chat_type(kind: &str) -> ChatTypeFilter {
    ChatTypeFilter {
        kinds: vec![kind.to_string()],
    }
}

pub fn private_chat() -> ChatTypeFilter {
    chat_type("private")
}

pub fn group_chat() -> ChatTypeFilter {
    ChatTypeFilter {
        kinds: vec!["group".to_string(), "supergroup".to_string()],
    }
}

#[derive(Debug, Clone, Default)]
pub struct HasPhotoFilter;

impl Filter for HasPhotoFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            Ok(ctx
                .message()
                .map(|m: &Message| !m.photo.is_empty())
                .unwrap_or(false))
        })
    }
}

pub fn has_photo() -> HasPhotoFilter {
    HasPhotoFilter
}

#[derive(Debug, Clone, Default)]
pub struct HasMediaFilter;

impl Filter for HasMediaFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move {
            Ok(match ctx.message() {
                Some(message) => {
                    !message.photo.is_empty()
                        || message.document.is_some()
                        || message.video.is_some()
                        || message.animation.is_some()
                        || message.audio.is_some()
                        || message.voice.is_some()
                        || message.sticker.is_some()
                        || message.video_note.is_some()
                }
                None => false,
            })
        })
    }
}

pub fn has_media() -> HasMediaFilter {
    HasMediaFilter
}

#[derive(Debug, Clone)]
pub struct FromUserFilter {
    pub user_id: i64,
}

impl Filter for FromUserFilter {
    fn check<'a>(&'a self, ctx: &'a Context) -> BoxFuture<'a, BotResult<bool>> {
        Box::pin(async move { Ok(ctx.user_id() == Some(self.user_id)) })
    }
}

pub fn from_user(user_id: i64) -> FromUserFilter {
    FromUserFilter { user_id }
}
