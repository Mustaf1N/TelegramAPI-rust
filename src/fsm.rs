use crate::error::BotResult;
use crate::utils::BoxFuture;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StorageKey {
    pub chat_id: i64,
    pub user_id: i64,
}

impl StorageKey {
    pub fn new(chat_id: i64, user_id: i64) -> Self {
        Self { chat_id, user_id }
    }
}

#[derive(Debug, Default)]
struct StateData {
    state: Option<String>,
    data: HashMap<String, Value>,
}

pub trait Storage: Send + Sync {
    fn get_state<'a>(&'a self, key: &'a StorageKey) -> BoxFuture<'a, BotResult<Option<String>>>;
    fn set_state<'a>(
        &'a self,
        key: &'a StorageKey,
        state: Option<String>,
    ) -> BoxFuture<'a, BotResult<()>>;
    fn get_data<'a>(
        &'a self,
        key: &'a StorageKey,
    ) -> BoxFuture<'a, BotResult<HashMap<String, Value>>>;
    fn set_data<'a>(
        &'a self,
        key: &'a StorageKey,
        data: HashMap<String, Value>,
    ) -> BoxFuture<'a, BotResult<()>>;
    fn clear<'a>(&'a self, key: &'a StorageKey) -> BoxFuture<'a, BotResult<()>>;
}

#[derive(Debug, Default)]
pub struct MemoryStorage {
    states: RwLock<HashMap<StorageKey, StateData>>,
}

impl MemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Storage for MemoryStorage {
    fn get_state<'a>(&'a self, key: &'a StorageKey) -> BoxFuture<'a, BotResult<Option<String>>> {
        Box::pin(async move {
            let map = self.states.read().await;
            Ok(map.get(key).and_then(|e| e.state.clone()))
        })
    }

    fn set_state<'a>(
        &'a self,
        key: &'a StorageKey,
        state: Option<String>,
    ) -> BoxFuture<'a, BotResult<()>> {
        Box::pin(async move {
            self.states
                .write()
                .await
                .entry(key.clone())
                .or_default()
                .state = state;
            Ok(())
        })
    }

    fn get_data<'a>(
        &'a self,
        key: &'a StorageKey,
    ) -> BoxFuture<'a, BotResult<HashMap<String, Value>>> {
        Box::pin(async move {
            let map = self.states.read().await;
            Ok(map.get(key).map(|e| e.data.clone()).unwrap_or_default())
        })
    }

    fn set_data<'a>(
        &'a self,
        key: &'a StorageKey,
        data: HashMap<String, Value>,
    ) -> BoxFuture<'a, BotResult<()>> {
        Box::pin(async move {
            self.states
                .write()
                .await
                .entry(key.clone())
                .or_default()
                .data = data;
            Ok(())
        })
    }

    fn clear<'a>(&'a self, key: &'a StorageKey) -> BoxFuture<'a, BotResult<()>> {
        Box::pin(async move {
            self.states.write().await.remove(key);
            Ok(())
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct State(pub String);

impl State {
    pub fn new(group: &str, name: &str) -> Self {
        Self(format!("{group}:{name}"))
    }
}

impl From<&str> for State {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for State {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[derive(Clone)]
pub struct FsmContext {
    storage: Arc<dyn Storage>,
    key: StorageKey,
}

impl FsmContext {
    pub fn new(storage: Arc<dyn Storage>, key: StorageKey) -> Self {
        Self { storage, key }
    }

    pub async fn get_state(&self) -> BotResult<Option<String>> {
        self.storage.get_state(&self.key).await
    }

    pub async fn set_state(&self, state: impl Into<Option<State>>) -> BotResult<()> {
        let state = state.into().map(|s| s.0);
        self.storage.set_state(&self.key, state).await
    }

    pub async fn clear(&self) -> BotResult<()> {
        self.storage.clear(&self.key).await
    }

    pub async fn get<T: DeserializeOwned>(&self, name: &str) -> BotResult<Option<T>> {
        let data = self.storage.get_data(&self.key).await?;
        match data.get(name) {
            Some(value) => Ok(Some(serde_json::from_value(value.clone())?)),
            None => Ok(None),
        }
    }

    pub async fn set(&self, name: &str, value: impl Serialize) -> BotResult<()> {
        let mut data = self.storage.get_data(&self.key).await?;
        data.insert(name.to_string(), serde_json::to_value(value)?);
        self.storage.set_data(&self.key, data).await
    }
}
