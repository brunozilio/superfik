//! The model providers' APIs behind one trait: a turn of conversation in,
//! streamed deltas and the assistant's message out.

pub mod anthropic;
mod cancellable_http;
pub mod chat;
pub mod http;
pub mod openai;
pub mod providers;
pub mod scripted;
pub mod sse;

use std::sync::atomic::AtomicBool;

use serde_json::Value;
use superfik_core::Effort;
use superfik_core::provider::ProviderKey;

use crate::transcript::{Message, StopReason, Usage};

/// A tool as the model sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    /// JSON Schema of its input.
    pub schema: Value,
}

/// What one call to the model sends.
#[derive(Debug, Clone)]
pub struct TurnRequest {
    pub model: String,
    pub system: String,
    pub messages: Vec<Message>,
    pub tools: Vec<ToolSpec>,
    pub effort: Effort,
    pub max_tokens: u32,
}

/// What arrives while the model writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delta {
    Text(String),
    Thinking(String),
}

/// The model's whole answer to a turn.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub message: Message,
    pub stop: StopReason,
    pub usage: Usage,
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum ModelError {
    /// No account of this provider is connected, or its credentials were
    /// refused.
    #[error("not signed in: {0}")]
    Unauthorized(String),
    /// The provider is busy or the account hit its limits; worth retrying.
    #[error("rate limited: {0}")]
    Overloaded(String),
    /// The prompt does not fit the model's context window.
    #[error("the conversation is too long for the model: {0}")]
    TooLong(String),
    #[error("{0}")]
    Provider(String),
    #[error("could not reach the provider: {0}")]
    Network(String),
    #[error("cancelled")]
    Cancelled,
}

impl From<superfik_plugins::providers::ProviderError> for ModelError {
    fn from(error: superfik_plugins::providers::ProviderError) -> Self {
        use superfik_plugins::providers::ProviderError;
        match error {
            ProviderError::Unauthorized(why) => Self::Unauthorized(why),
            ProviderError::Invalid(why) => Self::Provider(why),
        }
    }
}

impl ModelError {
    /// Whether the same request may succeed if sent again shortly.
    pub const fn is_transient(&self) -> bool {
        matches!(self, Self::Overloaded(_) | Self::Network(_))
    }
}

/// Where a client's API key comes from: asked before every call, so a key
/// replaced meanwhile is used.
pub trait KeySource: Send + Sync {
    fn key(&self) -> Result<ProviderKey, ModelError>;
    fn replace(&self, _value: &str) -> Result<(), ModelError> {
        Ok(())
    }
}

/// A key fixed for the client's life.
impl KeySource for ProviderKey {
    fn replace(&self, value: &str) -> Result<(), ModelError> {
        ProviderKey::replace(self, value).map_err(ModelError::Provider)
    }
    fn key(&self) -> Result<ProviderKey, ModelError> {
        self.current().map_err(ModelError::Unauthorized)
    }
}

/// One provider's API. Implementations stream: `on` sees each delta as it
/// arrives, and `stop` going true ends the call with
/// [`ModelError::Cancelled`].
pub trait ModelApi: Send + Sync {
    fn turn(&self, request: &TurnRequest, on: &mut dyn FnMut(Delta), stop: &AtomicBool) -> Result<Reply, ModelError>;
}
