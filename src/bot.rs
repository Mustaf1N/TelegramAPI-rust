use crate::api::{ApiClient, MessageOrBool};
use crate::error::BotResult;
use crate::fsm::{MemoryStorage, Storage};
use crate::params::*;
use crate::types::*;
use std::sync::{Arc, RwLock};

/// The bot handle handlers work with. Clones share one client and storage.
#[derive(Clone)]
pub struct Bot {
    api: ApiClient,
    storage: Arc<dyn Storage>,
    username: Arc<RwLock<Option<String>>>,
}

impl Bot {
    pub fn new(token: impl Into<String>) -> Self {
        Self::with_client(ApiClient::new(token))
    }

    /// Start from a preconfigured client (local server, custom retries).
    pub fn with_client(api: ApiClient) -> Self {
        Self {
            api,
            storage: Arc::new(MemoryStorage::new()),
            username: Arc::new(RwLock::new(None)),
        }
    }

    /// Use your own FSM storage (Redis, Postgres, ...).
    pub fn with_storage(mut self, storage: Arc<dyn Storage>) -> Self {
        self.storage = storage;
        self
    }

    /// The raw client, for anything not wrapped here.
    pub fn api(&self) -> &ApiClient {
        &self.api
    }

    pub fn storage(&self) -> Arc<dyn Storage> {
        self.storage.clone()
    }

    /// Bot username (no `@`), known after `get_me` ran.
    pub fn username(&self) -> Option<String> {
        self.username.read().ok().and_then(|g| g.clone())
    }

    /// `getMe` — also caches the username used for `/cmd@BotName` matching.
    pub async fn get_me(&self) -> BotResult<User> {
        let me = self.api.get_me().await?;
        if let Some(name) = &me.username {
            if let Ok(mut guard) = self.username.write() {
                *guard = Some(name.clone());
            }
        }
        Ok(me)
    }

    pub async fn send_message(&self, params: &SendMessageParams) -> BotResult<Message> {
        self.api.send_message(params).await
    }

    /// Plain text message, the 90% case.
    pub async fn send_text(&self, chat_id: i64, text: impl Into<String>) -> BotResult<Message> {
        self.api
            .send_message(&SendMessageParams::new(chat_id, text.into()))
            .await
    }

    pub async fn edit_message_text(
        &self,
        params: &EditMessageTextParams,
    ) -> BotResult<MessageOrBool> {
        self.api.edit_message_text(params).await
    }

    pub async fn delete_message(&self, chat_id: i64, message_id: i64) -> BotResult<bool> {
        self.api.delete_message(chat_id, message_id).await
    }

    pub async fn send_photo(&self, params: &SendPhotoParams) -> BotResult<Message> {
        self.api.send_photo(params).await
    }

    pub async fn send_document(&self, params: &SendDocumentParams) -> BotResult<Message> {
        self.api.send_document(params).await
    }

    pub async fn send_video(&self, params: &SendVideoParams) -> BotResult<Message> {
        self.api.send_video(params).await
    }

    pub async fn send_photo_bytes(
        &self,
        chat_id: i64,
        bytes: Vec<u8>,
        filename: &str,
        caption: Option<&str>,
    ) -> BotResult<Message> {
        self.api
            .send_photo_bytes(chat_id, bytes, filename, caption)
            .await
    }

    pub async fn send_document_bytes(
        &self,
        chat_id: i64,
        bytes: Vec<u8>,
        filename: &str,
        caption: Option<&str>,
    ) -> BotResult<Message> {
        self.api
            .send_document_bytes(chat_id, bytes, filename, caption)
            .await
    }

    pub async fn answer_inline_query(&self, params: &AnswerInlineQueryParams) -> BotResult<bool> {
        self.api.answer_inline_query(params).await
    }

    pub async fn get_file(&self, file_id: &str) -> BotResult<File> {
        self.api.get_file(file_id).await
    }

    pub async fn download_file(&self, file_path: &str) -> BotResult<Vec<u8>> {
        self.api.download_file(file_path).await
    }

    pub async fn set_my_commands(&self, commands: &[BotCommand]) -> BotResult<bool> {
        self.api.set_my_commands(commands, None).await
    }

    pub async fn delete_webhook(&self, drop_pending: bool) -> BotResult<bool> {
        self.api.delete_webhook(drop_pending).await
    }
}
