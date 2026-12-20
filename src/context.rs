use crate::api::MessageOrBool;
use crate::bot::Bot;
use crate::error::BotResult;
use crate::fsm::FsmContext;
use crate::params::{EditMessageTextParams, ReplyMarkup, SendMessageParams};
use crate::types::*;
use crate::utils::ParsedCommand;

/// What a handler gets: the update, the bot, this dialog's FSM context,
/// and the parsed command if the message was one.
#[derive(Clone)]
pub struct Context {
    pub update: Update,
    pub bot: Bot,
    pub fsm: FsmContext,
    pub command: Option<ParsedCommand>,
}

impl Context {
    pub fn new(update: Update, bot: Bot, fsm: FsmContext, command: Option<ParsedCommand>) -> Self {
        Self {
            update,
            bot,
            fsm,
            command,
        }
    }

    /// The message of this update — direct, or the one a callback came from.
    pub fn message(&self) -> Option<&Message> {
        self.update
            .message
            .as_ref()
            .or_else(|| self.update.edited_message.as_ref())
            .or_else(|| self.update.channel_post.as_ref())
            .or_else(|| self.update.edited_channel_post.as_ref())
            .or_else(|| {
                self.update
                    .callback_query
                    .as_ref()
                    .and_then(|q| q.message.as_ref())
            })
    }

    /// Only real messages, no callback fallback.
    pub fn direct_message(&self) -> Option<&Message> {
        self.update
            .message
            .as_ref()
            .or_else(|| self.update.edited_message.as_ref())
            .or_else(|| self.update.channel_post.as_ref())
            .or_else(|| self.update.edited_channel_post.as_ref())
    }

    pub fn callback_query(&self) -> Option<&CallbackQuery> {
        self.update.callback_query.as_ref()
    }

    pub fn inline_query(&self) -> Option<&InlineQuery> {
        self.update.inline_query.as_ref()
    }

    pub fn chat_id(&self) -> Option<i64> {
        if let Some(message) = self.message() {
            return Some(message.chat.id);
        }
        if let Some(u) = &self.update.chat_member {
            return Some(u.chat.id);
        }
        if let Some(u) = &self.update.my_chat_member {
            return Some(u.chat.id);
        }
        if let Some(r) = &self.update.chat_join_request {
            return Some(r.chat.id);
        }
        if let Some(b) = &self.update.chat_boost {
            return Some(b.chat.id);
        }
        if let Some(a) = &self.update.poll_answer {
            if let Some(chat) = &a.voter_chat {
                return Some(chat.id);
            }
        }
        None
    }

    pub fn user_id(&self) -> Option<i64> {
        if let Some(m) = self.direct_message() {
            if let Some(from) = &m.from {
                return Some(from.id);
            }
        }
        if let Some(q) = &self.update.callback_query {
            if let Some(from) = &q.from {
                return Some(from.id);
            }
        }
        if let Some(q) = &self.update.inline_query {
            return Some(q.from.id);
        }
        if let Some(c) = &self.update.chosen_inline_result {
            return Some(c.from.id);
        }
        if let Some(u) = &self.update.chat_member {
            return Some(u.from.id);
        }
        if let Some(u) = &self.update.my_chat_member {
            return Some(u.from.id);
        }
        if let Some(r) = &self.update.chat_join_request {
            return Some(r.from.id);
        }
        if let Some(a) = &self.update.poll_answer {
            if let Some(user) = &a.user {
                return Some(user.id);
            }
        }
        None
    }

    /// Message text (or the inline query string for inline updates).
    pub fn text(&self) -> Option<&str> {
        self.direct_message()
            .and_then(|m| m.text.as_deref())
            .or_else(|| self.update.inline_query.as_ref().map(|q| q.query.as_str()))
    }

    pub async fn reply(&self, text: impl Into<String>) -> BotResult<Message> {
        self.bot
            .send_text(self.require_chat_id()?, text.into())
            .await
    }

    pub async fn reply_with_markup(
        &self,
        text: impl Into<String>,
        markup: impl Into<ReplyMarkup>,
    ) -> BotResult<Message> {
        let params = SendMessageParams::new(self.require_chat_id()?, text.into())
            .with_reply_markup(markup.into());
        self.bot.send_message(&params).await
    }

    fn require_chat_id(&self) -> BotResult<i64> {
        self.chat_id()
            .ok_or_else(|| crate::error::BotError::Message("this update has no chat".into()))
    }

    /// Acknowledge a button press (stops the loading spinner).
    /// No-op returning `Ok(false)` when there is no callback.
    pub async fn answer_callback(&self, text: Option<&str>) -> BotResult<bool> {
        match &self.update.callback_query {
            Some(q) => {
                self.bot
                    .api()
                    .answer_callback_query(&q.id, text, false)
                    .await
            }
            None => Ok(false),
        }
    }

    /// Rewrite the text of the message a callback came from.
    pub async fn edit_current_text(&self, text: impl Into<String>) -> BotResult<MessageOrBool> {
        let query = self.update.callback_query.as_ref().ok_or_else(|| {
            crate::error::BotError::Message("no callback query in this update".into())
        })?;
        let message = query.message.as_ref().ok_or_else(|| {
            crate::error::BotError::Message("callback query has no message".into())
        })?;
        let params = EditMessageTextParams::new(message.chat.id, message.message_id, text.into());
        self.bot.edit_message_text(&params).await
    }
}
