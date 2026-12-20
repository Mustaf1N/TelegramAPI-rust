use crate::error::{BotError, BotResult};
use crate::params::*;
use crate::types::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::json;
use std::time::Duration;

pub const DEFAULT_BASE_URL: &str = "https://api.telegram.org";

/// The raw Bot API client: token, base URL (point it at a local Bot API
/// server if you need big uploads), pooled HTTP, and retry policy.
#[derive(Clone)]
pub struct ApiClient {
    http: reqwest::Client,
    base_url: String,
    token: String,
    max_retries: u32,
}

impl ApiClient {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            http: reqwest::Client::builder()
                .pool_idle_timeout(Duration::from_secs(90))
                .timeout(Duration::from_secs(60))
                .user_agent("telegram-api-rust/0.1")
                .build()
                .unwrap_or_default(),
            base_url: DEFAULT_BASE_URL.to_string(),
            token: token.into(),
            max_retries: 3,
        }
    }

    /// Talk to a local Bot API server instead of api.telegram.org.
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into().trim_end_matches('/').to_string();
        self
    }

    /// Retries before giving up (default 3). 429s wait for Telegram's
    /// `retry_after`; network errors back off exponentially.
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    fn endpoint(&self, method: &str) -> String {
        format!("{}/bot{}/{}", self.base_url, self.token, method)
    }

    /// Call any method by name and decode the `result` field into `T`.
    /// Escape hatch for methods not wrapped below.
    pub async fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: &impl Serialize,
    ) -> BotResult<T> {
        for attempt in 0..=self.max_retries {
            match self.call_once::<T>(method, params).await {
                Ok(value) => return Ok(value),
                Err(error) => {
                    let is_last = attempt == self.max_retries;
                    match retry_delay(&error, attempt) {
                        Some(delay) if !is_last => {
                            tracing::warn!(
                                method,
                                attempt,
                                delay_ms = delay.as_millis(),
                                "retrying telegram api call"
                            );
                            tokio::time::sleep(delay).await;
                        }
                        _ => return Err(error),
                    }
                }
            }
        }
        Err(BotError::Message("unreachable retry loop".to_string()))
    }

    async fn call_once<T: DeserializeOwned>(
        &self,
        method: &str,
        params: &impl Serialize,
    ) -> BotResult<T> {
        let url = self.endpoint(method);
        let response = self.http.post(&url).json(params).send().await?;
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        decode_envelope::<T>(method, status.as_u16() as i64, &body)
    }

    /// Multipart call for uploads. `files` is `(field, filename, bytes)`.
    pub async fn call_multipart<T: DeserializeOwned>(
        &self,
        method: &str,
        mut form: reqwest::multipart::Form,
        files: Vec<(String, String, Vec<u8>)>,
    ) -> BotResult<T> {
        for (name, filename, bytes) in files {
            let part = reqwest::multipart::Part::bytes(bytes).file_name(filename);
            form = form.part(name, part);
        }
        for attempt in 0..=self.max_retries {
            let attempt_form = form.try_clone().ok_or_else(|| {
                BotError::Message("multipart form cannot be cloned for retry".to_string())
            })?;
            match self.call_multipart_once::<T>(method, attempt_form).await {
                Ok(value) => return Ok(value),
                Err(error) => {
                    let is_last = attempt == self.max_retries;
                    match retry_delay(&error, attempt) {
                        Some(delay) if !is_last => {
                            tracing::warn!(
                                method,
                                attempt,
                                delay_ms = delay.as_millis(),
                                "retrying telegram api call"
                            );
                            tokio::time::sleep(delay).await;
                        }
                        _ => return Err(error),
                    }
                }
            }
        }
        Err(BotError::Message("unreachable retry loop".to_string()))
    }

    async fn call_multipart_once<T: DeserializeOwned>(
        &self,
        method: &str,
        form: reqwest::multipart::Form,
    ) -> BotResult<T> {
        let url = self.endpoint(method);
        let response = self.http.post(&url).multipart(form).send().await?;
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        decode_envelope::<T>(method, status.as_u16() as i64, &body)
    }

    /// Fetch a file's bytes by the `file_path` returned from `get_file`.
    pub async fn download_file(&self, file_path: &str) -> BotResult<Vec<u8>> {
        let url = format!(
            "{}/file/bot{}/{}",
            self.base_url,
            self.token,
            file_path.trim_start_matches('/')
        );
        Ok(self.http.get(&url).send().await?.bytes().await?.to_vec())
    }

    pub async fn get_me(&self) -> BotResult<User> {
        self.call("getMe", &json!({})).await
    }

    pub async fn delete_webhook(&self, drop_pending: bool) -> BotResult<bool> {
        self.call(
            "deleteWebhook",
            &json!({ "drop_pending_updates": drop_pending }),
        )
        .await
    }

    pub async fn get_webhook_info(&self) -> BotResult<WebhookInfo> {
        self.call("getWebhookInfo", &json!({})).await
    }

    pub async fn send_message(&self, params: &SendMessageParams) -> BotResult<Message> {
        self.call("sendMessage", params).await
    }

    pub async fn edit_message_text(
        &self,
        params: &EditMessageTextParams,
    ) -> BotResult<MessageOrBool> {
        self.call("editMessageText", params).await
    }

    pub async fn delete_message(&self, chat_id: i64, message_id: i64) -> BotResult<bool> {
        self.call(
            "deleteMessage",
            &json!({ "chat_id": chat_id, "message_id": message_id }),
        )
        .await
    }

    pub async fn forward_message(
        &self,
        chat_id: i64,
        from_chat_id: i64,
        message_id: i64,
    ) -> BotResult<Message> {
        self.call(
            "forwardMessage",
            &json!({
                "chat_id": chat_id, "from_chat_id": from_chat_id, "message_id": message_id
            }),
        )
        .await
    }

    pub async fn copy_message(
        &self,
        chat_id: i64,
        from_chat_id: i64,
        message_id: i64,
    ) -> BotResult<Message> {
        self.call(
            "copyMessage",
            &json!({
                "chat_id": chat_id, "from_chat_id": from_chat_id, "message_id": message_id
            }),
        )
        .await
    }

    pub async fn pin_chat_message(
        &self,
        chat_id: i64,
        message_id: i64,
        disable_notification: bool,
    ) -> BotResult<bool> {
        self.call("pinChatMessage", &json!({
            "chat_id": chat_id, "message_id": message_id, "disable_notification": disable_notification
        }))
        .await
    }

    pub async fn unpin_chat_message(
        &self,
        chat_id: i64,
        message_id: Option<i64>,
    ) -> BotResult<bool> {
        let mut body = json!({ "chat_id": chat_id });
        if let Some(message_id) = message_id {
            body["message_id"] = json!(message_id);
        }
        self.call("unpinChatMessage", &body).await
    }

    pub async fn unpin_all_chat_messages(&self, chat_id: i64) -> BotResult<bool> {
        self.call("unpinAllChatMessages", &json!({ "chat_id": chat_id }))
            .await
    }

    pub async fn send_chat_action(&self, chat_id: i64, action: &str) -> BotResult<bool> {
        self.call(
            "sendChatAction",
            &json!({ "chat_id": chat_id, "action": action }),
        )
        .await
    }

    pub async fn answer_callback_query(
        &self,
        callback_query_id: &str,
        text: Option<&str>,
        show_alert: bool,
    ) -> BotResult<bool> {
        let mut body = json!({ "callback_query_id": callback_query_id });
        if let Some(text) = text {
            body["text"] = json!(text);
        }
        if show_alert {
            body["show_alert"] = json!(true);
        }
        self.call("answerCallbackQuery", &body).await
    }

    pub async fn send_photo(&self, params: &SendPhotoParams) -> BotResult<Message> {
        self.call("sendPhoto", params).await
    }

    pub async fn send_document(&self, params: &SendDocumentParams) -> BotResult<Message> {
        self.call("sendDocument", params).await
    }

    pub async fn send_video(&self, params: &SendVideoParams) -> BotResult<Message> {
        self.call("sendVideo", params).await
    }

    pub async fn send_animation(&self, params: &SendAnimationParams) -> BotResult<Message> {
        self.call("sendAnimation", params).await
    }

    pub async fn send_audio(&self, params: &SendAudioParams) -> BotResult<Message> {
        self.call("sendAudio", params).await
    }

    pub async fn send_voice(&self, params: &SendVoiceParams) -> BotResult<Message> {
        self.call("sendVoice", params).await
    }

    pub async fn send_video_note(&self, chat_id: i64, video_note: &str) -> BotResult<Message> {
        self.call(
            "sendVideoNote",
            &json!({ "chat_id": chat_id, "video_note": video_note }),
        )
        .await
    }

    pub async fn send_sticker(&self, chat_id: i64, sticker: &str) -> BotResult<Message> {
        self.call(
            "sendSticker",
            &json!({ "chat_id": chat_id, "sticker": sticker }),
        )
        .await
    }

    pub async fn send_media_group(
        &self,
        chat_id: i64,
        media: &[InputMedia],
    ) -> BotResult<Vec<Message>> {
        self.call(
            "sendMediaGroup",
            &json!({ "chat_id": chat_id, "media": media }),
        )
        .await
    }

    pub async fn send_location(
        &self,
        chat_id: i64,
        latitude: f64,
        longitude: f64,
    ) -> BotResult<Message> {
        self.call(
            "sendLocation",
            &json!({ "chat_id": chat_id, "latitude": latitude, "longitude": longitude }),
        )
        .await
    }

    pub async fn send_venue(
        &self,
        chat_id: i64,
        latitude: f64,
        longitude: f64,
        title: &str,
        address: &str,
    ) -> BotResult<Message> {
        self.call("sendVenue", &json!({
            "chat_id": chat_id, "latitude": latitude, "longitude": longitude, "title": title, "address": address
        }))
        .await
    }

    pub async fn send_contact(
        &self,
        chat_id: i64,
        phone_number: &str,
        first_name: &str,
    ) -> BotResult<Message> {
        self.call(
            "sendContact",
            &json!({ "chat_id": chat_id, "phone_number": phone_number, "first_name": first_name }),
        )
        .await
    }

    pub async fn send_poll(&self, params: &SendPollParams) -> BotResult<Message> {
        self.call("sendPoll", params).await
    }

    pub async fn send_dice(&self, chat_id: i64, emoji: Option<&str>) -> BotResult<Message> {
        let mut body = json!({ "chat_id": chat_id });
        if let Some(emoji) = emoji {
            body["emoji"] = json!(emoji);
        }
        self.call("sendDice", &body).await
    }

    pub async fn edit_message_media(
        &self,
        chat_id: i64,
        message_id: i64,
        media: &InputMedia,
    ) -> BotResult<MessageOrBool> {
        self.call(
            "editMessageMedia",
            &json!({ "chat_id": chat_id, "message_id": message_id, "media": media }),
        )
        .await
    }

    pub async fn edit_message_caption(
        &self,
        chat_id: i64,
        message_id: i64,
        caption: &str,
    ) -> BotResult<MessageOrBool> {
        self.call(
            "editMessageCaption",
            &json!({ "chat_id": chat_id, "message_id": message_id, "caption": caption }),
        )
        .await
    }

    pub async fn edit_message_reply_markup(
        &self,
        chat_id: i64,
        message_id: i64,
        markup: &InlineKeyboardMarkup,
    ) -> BotResult<MessageOrBool> {
        self.call(
            "editMessageReplyMarkup",
            &json!({ "chat_id": chat_id, "message_id": message_id, "reply_markup": markup }),
        )
        .await
    }

    pub async fn send_photo_bytes(
        &self,
        chat_id: i64,
        bytes: Vec<u8>,
        filename: &str,
        caption: Option<&str>,
    ) -> BotResult<Message> {
        let mut form = reqwest::multipart::Form::new().text("chat_id", chat_id.to_string());
        if let Some(caption) = caption {
            form = form.text("caption", caption.to_string());
        }
        self.call_multipart(
            "sendPhoto",
            form,
            vec![("photo".into(), filename.into(), bytes)],
        )
        .await
    }

    pub async fn send_document_bytes(
        &self,
        chat_id: i64,
        bytes: Vec<u8>,
        filename: &str,
        caption: Option<&str>,
    ) -> BotResult<Message> {
        let mut form = reqwest::multipart::Form::new().text("chat_id", chat_id.to_string());
        if let Some(caption) = caption {
            form = form.text("caption", caption.to_string());
        }
        self.call_multipart(
            "sendDocument",
            form,
            vec![("document".into(), filename.into(), bytes)],
        )
        .await
    }

    pub async fn send_video_bytes(
        &self,
        chat_id: i64,
        bytes: Vec<u8>,
        filename: &str,
        caption: Option<&str>,
    ) -> BotResult<Message> {
        let mut form = reqwest::multipart::Form::new().text("chat_id", chat_id.to_string());
        if let Some(caption) = caption {
            form = form.text("caption", caption.to_string());
        }
        self.call_multipart(
            "sendVideo",
            form,
            vec![("video".into(), filename.into(), bytes)],
        )
        .await
    }

    pub async fn send_audio_bytes(
        &self,
        chat_id: i64,
        bytes: Vec<u8>,
        filename: &str,
        title: Option<&str>,
    ) -> BotResult<Message> {
        let mut form = reqwest::multipart::Form::new().text("chat_id", chat_id.to_string());
        if let Some(title) = title {
            form = form.text("title", title.to_string());
        }
        self.call_multipart(
            "sendAudio",
            form,
            vec![("audio".into(), filename.into(), bytes)],
        )
        .await
    }

    pub async fn send_voice_bytes(
        &self,
        chat_id: i64,
        bytes: Vec<u8>,
        filename: &str,
    ) -> BotResult<Message> {
        let form = reqwest::multipart::Form::new().text("chat_id", chat_id.to_string());
        self.call_multipart(
            "sendVoice",
            form,
            vec![("voice".into(), filename.into(), bytes)],
        )
        .await
    }

    pub async fn answer_inline_query(&self, params: &AnswerInlineQueryParams) -> BotResult<bool> {
        self.call("answerInlineQuery", params).await
    }

    pub async fn get_chat(&self, chat_id: i64) -> BotResult<Chat> {
        self.call("getChat", &json!({ "chat_id": chat_id })).await
    }

    pub async fn get_chat_member(&self, chat_id: i64, user_id: i64) -> BotResult<ChatMember> {
        self.call(
            "getChatMember",
            &json!({ "chat_id": chat_id, "user_id": user_id }),
        )
        .await
    }

    pub async fn get_chat_members_count(&self, chat_id: i64) -> BotResult<i64> {
        self.call("getChatMembersCount", &json!({ "chat_id": chat_id }))
            .await
    }

    pub async fn leave_chat(&self, chat_id: i64) -> BotResult<bool> {
        self.call("leaveChat", &json!({ "chat_id": chat_id })).await
    }

    pub async fn kick_chat_member(&self, chat_id: i64, user_id: i64) -> BotResult<bool> {
        self.call(
            "kickChatMember",
            &json!({ "chat_id": chat_id, "user_id": user_id }),
        )
        .await
    }

    pub async fn unban_chat_member(&self, chat_id: i64, user_id: i64) -> BotResult<bool> {
        self.call(
            "unbanChatMember",
            &json!({ "chat_id": chat_id, "user_id": user_id }),
        )
        .await
    }

    pub async fn restrict_chat_member(
        &self,
        chat_id: i64,
        user_id: i64,
        permissions: &ChatPermissions,
    ) -> BotResult<bool> {
        self.call(
            "restrictChatMember",
            &json!({ "chat_id": chat_id, "user_id": user_id, "permissions": permissions }),
        )
        .await
    }

    pub async fn promote_chat_member(&self, chat_id: i64, user_id: i64) -> BotResult<bool> {
        self.call(
            "promoteChatMember",
            &json!({ "chat_id": chat_id, "user_id": user_id }),
        )
        .await
    }

    pub async fn export_chat_invite_link(&self, chat_id: i64) -> BotResult<String> {
        self.call("exportChatInviteLink", &json!({ "chat_id": chat_id }))
            .await
    }

    pub async fn set_chat_title(&self, chat_id: i64, title: &str) -> BotResult<bool> {
        self.call(
            "setChatTitle",
            &json!({ "chat_id": chat_id, "title": title }),
        )
        .await
    }

    pub async fn set_chat_description(
        &self,
        chat_id: i64,
        description: Option<&str>,
    ) -> BotResult<bool> {
        let mut body = json!({ "chat_id": chat_id });
        if let Some(description) = description {
            body["description"] = json!(description);
        }
        self.call("setChatDescription", &body).await
    }

    pub async fn set_chat_sticker_set(
        &self,
        chat_id: i64,
        sticker_set_name: &str,
    ) -> BotResult<bool> {
        self.call(
            "setChatStickerSet",
            &json!({ "chat_id": chat_id, "sticker_set_name": sticker_set_name }),
        )
        .await
    }

    pub async fn delete_chat_sticker_set(&self, chat_id: i64) -> BotResult<bool> {
        self.call("deleteChatStickerSet", &json!({ "chat_id": chat_id }))
            .await
    }

    pub async fn get_file(&self, file_id: &str) -> BotResult<File> {
        self.call("getFile", &json!({ "file_id": file_id })).await
    }

    pub async fn set_my_commands(
        &self,
        commands: &[BotCommand],
        scope: Option<&BotCommandScope>,
    ) -> BotResult<bool> {
        let mut body = json!({ "commands": commands });
        if let Some(scope) = scope {
            body["scope"] = serde_json::to_value(scope)?;
        }
        self.call("setMyCommands", &body).await
    }

    pub async fn get_my_commands(
        &self,
        scope: Option<&BotCommandScope>,
    ) -> BotResult<Vec<BotCommand>> {
        let mut body = json!({});
        if let Some(scope) = scope {
            body["scope"] = serde_json::to_value(scope)?;
        }
        self.call("getMyCommands", &body).await
    }

    pub async fn delete_my_commands(&self, scope: Option<&BotCommandScope>) -> BotResult<bool> {
        let mut body = json!({});
        if let Some(scope) = scope {
            body["scope"] = serde_json::to_value(scope)?;
        }
        self.call("deleteMyCommands", &body).await
    }

    pub async fn send_invoice(&self, params: &SendInvoiceParams) -> BotResult<Message> {
        self.call("sendInvoice", params).await
    }

    pub async fn answer_pre_checkout_query(
        &self,
        id: &str,
        ok: bool,
        error_message: Option<&str>,
    ) -> BotResult<bool> {
        let mut body = json!({ "pre_checkout_query_id": id, "ok": ok });
        if let Some(error_message) = error_message {
            body["error_message"] = json!(error_message);
        }
        self.call("answerPreCheckoutQuery", &body).await
    }

    pub async fn answer_shipping_query(&self, id: &str, ok: bool) -> BotResult<bool> {
        self.call(
            "answerShippingQuery",
            &json!({ "shipping_query_id": id, "ok": ok }),
        )
        .await
    }

    pub async fn close(&self) -> BotResult<bool> {
        self.call("close", &json!({})).await
    }

    pub async fn logout(&self) -> BotResult<bool> {
        self.call("logout", &json!({})).await
    }

    pub async fn edit_forum_topic(
        &self,
        chat_id: i64,
        message_thread_id: i64,
        name: Option<&str>,
    ) -> BotResult<bool> {
        let mut body = json!({ "chat_id": chat_id, "message_thread_id": message_thread_id });
        if let Some(name) = name {
            body["name"] = json!(name);
        }
        self.call("editForumTopic", &body).await
    }

    pub async fn close_forum_topic(&self, chat_id: i64, message_thread_id: i64) -> BotResult<bool> {
        self.call(
            "closeForumTopic",
            &json!({ "chat_id": chat_id, "message_thread_id": message_thread_id }),
        )
        .await
    }

    pub async fn reopen_forum_topic(
        &self,
        chat_id: i64,
        message_thread_id: i64,
    ) -> BotResult<bool> {
        self.call(
            "reopenForumTopic",
            &json!({ "chat_id": chat_id, "message_thread_id": message_thread_id }),
        )
        .await
    }

    pub async fn delete_forum_topic(
        &self,
        chat_id: i64,
        message_thread_id: i64,
    ) -> BotResult<bool> {
        self.call(
            "deleteForumTopic",
            &json!({ "chat_id": chat_id, "message_thread_id": message_thread_id }),
        )
        .await
    }

    pub async fn approve_chat_join_request(&self, chat_id: i64, user_id: i64) -> BotResult<bool> {
        self.call(
            "approveChatJoinRequest",
            &json!({ "chat_id": chat_id, "user_id": user_id }),
        )
        .await
    }

    pub async fn decline_chat_join_request(&self, chat_id: i64, user_id: i64) -> BotResult<bool> {
        self.call(
            "declineChatJoinRequest",
            &json!({ "chat_id": chat_id, "user_id": user_id }),
        )
        .await
    }
}

/// How long to wait before retrying. Only 429 (Telegram's `retry_after`)
/// and network hiccups are worth retrying; other API errors are final.
fn retry_delay(error: &BotError, attempt: u32) -> Option<Duration> {
    match error {
        BotError::Api {
            code: 429,
            retry_after,
            ..
        } => Some(Duration::from_secs(retry_after.unwrap_or(1))),
        BotError::Http(e) if e.is_timeout() || e.is_connect() => {
            let shift = attempt.min(5);
            Some(Duration::from_millis(200u64 << shift).min(Duration::from_secs(5)))
        }
        _ => None,
    }
}

fn decode_envelope<T: DeserializeOwned>(
    method: &str,
    http_status: i64,
    body: &str,
) -> BotResult<T> {
    let value: serde_json::Value = match serde_json::from_str(body) {
        Ok(value) => value,
        Err(error) => {
            if body.is_empty() {
                return Err(BotError::Api {
                    method: method.to_string(),
                    code: http_status,
                    description: "empty response body".to_string(),
                    retry_after: None,
                });
            }
            return Err(BotError::Json(error));
        }
    };
    if !value.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
        return Err(BotError::Api {
            method: method.to_string(),
            code: value
                .get("error_code")
                .and_then(|v| v.as_i64())
                .unwrap_or(http_status),
            description: value
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown error")
                .to_string(),
            retry_after: value
                .get("parameters")
                .and_then(|p| p.get("retry_after"))
                .and_then(|v| v.as_u64()),
        });
    }
    match value.get("result") {
        Some(result) => serde_json::from_value(result.clone()).map_err(BotError::Json),
        None => Err(BotError::Api {
            method: method.to_string(),
            code: http_status,
            description: "missing result field in response".to_string(),
            retry_after: None,
        }),
    }
}

/// Edit methods return the edited message, or `true` for inline ones.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(untagged)]
pub enum MessageOrBool {
    Message(Message),
    Bool(bool),
}
