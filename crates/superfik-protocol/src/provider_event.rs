//! What a backend says about model providers.

use serde::{Deserialize, Serialize};
use superfik_core::provider::{ModelProvider, ProviderSummary};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProviderEvent {
    /// Every provider and the owner's account with each, after
    /// `ListProviders` or any change to them. Never a secret.
    Listed { providers: Vec<ProviderSummary> },
    /// How downloading the local model `id` goes (`DownloadModel`). After
    /// `Done` a client asks `ListModels` to offer it.
    Download { id: String, state: DownloadState },
    /// Connecting `provider` failed.
    Failed { provider: ModelProvider, message: String },
}

/// Where a local model's download is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "reason", rename_all = "snake_case")]
pub enum DownloadState {
    Started,
    /// Installing what runs local models, the first time.
    Preparing,
    /// `done` bytes are down, of `total` when Hugging Face said.
    Fetching {
        done: u64,
        total: Option<u64>,
    },
    Done,
    Failed(String),
}

impl DownloadState {
    /// Still going: neither done nor failed.
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Started | Self::Preparing | Self::Fetching { .. })
    }
}
