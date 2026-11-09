//! Engines, models and reasoning effort.

use serde::{Deserialize, Serialize};

/// The execution engine behind a run. New engines are added here first;
/// `Native` is Superfik's own engine calling provider APIs directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EngineKind {
    Codex,
    Kiro,
    Copilot,
    #[serde(alias = "ClaudeCode")]
    Native,
}

impl EngineKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Codex => "Codex",
            Self::Kiro => "Kiro",
            Self::Copilot => "Copilot",
            Self::Native => "Superfik",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelOption {
    /// Identifier passed to the engine (e.g. `claude-opus-5-5`).
    pub id: String,
    /// Human label shown in the UI (e.g. `Opus 5.5`).
    pub label: String,
    pub engine: EngineKind,
    /// Who serves the model's tokens (ADR 0014).
    #[serde(default)]
    pub provider: ModelProvider,
    /// Tokens its context window holds, when known (a local model's
    /// config says it); engines otherwise assume their provider's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<ModelCapabilities>,
    /// The provider account whose catalog listed it, and whose key a run
    /// of it uses. `None` for local models (and keys of earlier builds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<crate::ConnectionId>,
}

/// Capabilities returned by the connected account's model catalog.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelCapabilities {
    #[serde(default)]
    pub reasoning: bool,
    #[serde(default)]
    pub adaptive_thinking: bool,
    #[serde(default)]
    pub max_output_tokens: Option<u32>,
    #[serde(default)]
    pub auto_compact_token_limit: Option<u64>,
    #[serde(default)]
    pub effective_context_window_percent: Option<u32>,
    #[serde(default)]
    pub reasoning_levels: Vec<String>,
}

impl ModelOption {
    /// A model `engine` serves from Anthropic.
    pub fn new(engine: EngineKind, id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            engine,
            provider: ModelProvider::Anthropic,
            window: None,
            capabilities: None,
            account: None,
        }
    }

    pub fn served_by(self, provider: ModelProvider) -> Self {
        Self { provider, ..self }
    }

    /// Listed by the provider account `account`.
    pub fn of_account(self, account: crate::ConnectionId) -> Self {
        Self { account: Some(account), ..self }
    }

    /// The model holds `tokens` in its context window.
    pub fn with_window(self, tokens: u64) -> Self {
        Self { window: Some(tokens), ..self }
    }
}

/// Who serves a model's tokens: an API key, a subscription account, or
/// an open model run on this computer (ADR 0016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum ModelProvider {
    #[default]
    Anthropic,
    /// Codex models among them; `Codex` is what earlier builds called it.
    #[serde(alias = "Codex")]
    OpenAi,
    /// A ChatGPT subscription using OAuth.
    ChatGptSubscription,
    /// A Claude subscription using OAuth.
    ClaudeSubscription,
    /// An open model run on this computer (MLX).
    Local,
}

impl ModelProvider {
    /// The four remote providers, in Settings order. Subscriptions use
    /// browser sign-in; API providers use keys. Local needs no account.
    pub const ACCOUNTS: [Self; 4] =
        [Self::OpenAi, Self::Anthropic, Self::ChatGptSubscription, Self::ClaudeSubscription];

    pub const fn subscription(self) -> bool {
        matches!(self, Self::ChatGptSubscription | Self::ClaudeSubscription)
    }

    pub const fn plugin_id(self) -> &'static str {
        match self {
            Self::OpenAi => "openai",
            Self::Anthropic => "anthropic",
            Self::ChatGptSubscription => "openai-subscription",
            Self::ClaudeSubscription => "claude-subscription",
            Self::Local => "local",
        }
    }

    /// Whether calling it needs an account credential.
    pub const fn needs_account(self) -> bool {
        !matches!(self, Self::Local)
    }

    /// Its name, the same in every language.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Anthropic => "Anthropic API",
            Self::ChatGptSubscription => "ChatGPT Subscription",
            Self::ClaudeSubscription => "Claude Subscription",
            Self::OpenAi => "OpenAI API",
            Self::Local => "Local",
        }
    }

    /// The key of its mark among the brands.
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Anthropic | Self::ClaudeSubscription => "anthropic",
            Self::OpenAi | Self::ChatGptSubscription => "openai",
            Self::Local => "local",
        }
    }
}

/// Reasoning effort, ordered from cheapest to deepest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub enum Effort {
    Low,
    #[default]
    Medium,
    High,
    XHigh,
    Max,
}

impl Effort {
    pub const ALL: [Effort; 5] = [Self::Low, Self::Medium, Self::High, Self::XHigh, Self::Max];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::XHigh => "Extra",
            Self::Max => "Ultracode",
        }
    }

    /// Value understood by `claude --effort`.
    pub const fn cli_value(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
        }
    }

    /// Normalised position on the effort meter, in `0.0..=1.0`.
    pub fn level(self) -> f32 {
        let index = Self::ALL.iter().position(|e| *e == self).unwrap_or(0);
        index as f32 / (Self::ALL.len() - 1) as f32
    }

    /// Effort chosen from a normalised meter position.
    pub fn from_level(level: f32) -> Self {
        let max = (Self::ALL.len() - 1) as f32;
        let index = (level.clamp(0.0, 1.0) * max).round() as usize;
        Self::ALL[index]
    }

    pub fn is_ultra(self) -> bool {
        self == Self::Max
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_saved_before_providers_is_served_by_anthropic() {
        let old = r#"{"id":"claude-opus-5-5","label":"Opus 5.5","engine":"ClaudeCode"}"#;
        let model: ModelOption = serde_json::from_str(old).expect("old model");
        assert_eq!(model.provider, ModelProvider::Anthropic);
        let local = ModelOption::new(EngineKind::Native, "qwen", "Qwen").served_by(ModelProvider::Local);
        let json = serde_json::to_string(&local).expect("serialize");
        assert_eq!(serde_json::from_str::<ModelOption>(&json).expect("round trip"), local);
    }

    #[test]
    fn a_codex_model_saved_by_earlier_builds_is_served_by_openai() {
        let old = r#"{"id":"gpt-codex","label":"Codex","engine":"ClaudeCode","provider":"Codex"}"#;
        let model: ModelOption = serde_json::from_str(old).expect("old model");
        assert_eq!(model.provider, ModelProvider::OpenAi);
    }

    #[test]
    fn only_company_apis_need_an_account() {
        assert!(ModelProvider::ACCOUNTS.iter().all(|p| p.needs_account()));
        assert!(!ModelProvider::Local.needs_account());
    }

    #[test]
    fn effort_level_round_trips() {
        for effort in Effort::ALL {
            assert_eq!(Effort::from_level(effort.level()), effort);
        }
    }

    #[test]
    fn effort_level_is_clamped() {
        assert_eq!(Effort::from_level(-3.0), Effort::Low);
        assert_eq!(Effort::from_level(7.0), Effort::Max);
    }

    #[test]
    fn only_max_is_ultra() {
        assert!(Effort::Max.is_ultra());
        assert!(!Effort::High.is_ultra());
        assert_eq!(Effort::Max.label(), "Ultracode");
    }
}
