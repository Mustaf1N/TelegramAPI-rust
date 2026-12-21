use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum BotError {
    Http(reqwest::Error),
    Api {
        method: String,
        code: i64,
        description: String,
        retry_after: Option<u64>,
    },
    Json(serde_json::Error),
    Io(std::io::Error),
    Handler(String),
    Message(String),
}

impl fmt::Display for BotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(e) => write!(f, "http error: {e}"),
            Self::Api {
                method,
                code,
                description,
                retry_after,
            } => {
                write!(f, "telegram api {method} failed with {code}: {description}")?;
                if let Some(seconds) = retry_after {
                    write!(f, " (retry after {seconds}s)")?;
                }
                Ok(())
            }
            Self::Json(e) => write!(f, "json error: {e}"),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::Handler(m) => write!(f, "handler error: {m}"),
            Self::Message(m) => write!(f, "{m}"),
        }
    }
}

impl Error for BotError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Http(e) => Some(e),
            Self::Json(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::Api { .. } | Self::Handler(_) | Self::Message(_) => None,
        }
    }
}

impl From<reqwest::Error> for BotError {
    fn from(e: reqwest::Error) -> Self {
        Self::Http(e)
    }
}

impl From<serde_json::Error> for BotError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

impl From<std::io::Error> for BotError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<String> for BotError {
    fn from(m: String) -> Self {
        Self::Handler(m)
    }
}

impl From<&str> for BotError {
    fn from(m: &str) -> Self {
        Self::Handler(m.to_string())
    }
}

pub type BotResult<T> = Result<T, BotError>;
