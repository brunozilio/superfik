//! Events emitted by an engine while a run is in progress.

use serde::{Deserialize, Serialize};

use crate::agents::AgentStatus;
use crate::approval::{AgentAsk, AskId};
use crate::context::ResearchItem;
use crate::engines::EngineProblem;
use crate::failure::FailureKind;
use crate::ids::{Id, SessionId};
use crate::usage::{Compaction, ContextUsage};

#[derive(Debug)]
pub enum RunMarker {}
pub type RunId = Id<RunMarker>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    /// Short human summary of the input (query, path, command).
    pub summary: String,
    /// What the tool returned, once it has (clipped by the engine).
    #[serde(default)]
    pub output: Option<String>,
    /// The tool reported an error.
    #[serde(default)]
    pub failed: bool,
}

impl ToolCall {
    pub fn new(id: impl Into<String>, name: impl Into<String>, summary: impl Into<String>) -> Self {
        Self { id: id.into(), name: name.into(), summary: summary.into(), output: None, failed: false }
    }

    pub fn is_web(&self) -> bool {
        matches!(self.name.as_str(), "WebSearch" | "WebFetch")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EngineEvent {
    SessionStarted(SessionId),
    /// Usage for one provider call, including compaction and child agents.
    Usage(crate::billing::ModelUsage),
    StructuredOutput(serde_json::Value),
    TextDelta(String),
    ToolStarted(ToolCall),
    ToolFinished {
        id: String,
    },
    /// What the main-thread tool `id` returned, sent right after its
    /// `ToolFinished`.
    ToolResult {
        id: String,
        output: String,
        failed: bool,
    },
    ResearchFound(ResearchItem),
    /// The main agent started a sub-agent; `index` follows spawn order
    /// within the run, `kind` is the engine's agent type (`Explore`,
    /// `general-purpose`, a custom agent's name), `summary` its task in a
    /// few words and `prompt` the full instructions it was given.
    AgentSpawned {
        index: usize,
        kind: String,
        summary: String,
        #[serde(default)]
        prompt: String,
    },
    /// Something the sub-agent at `index` did in its own session: one of
    /// `TextDelta`, `ToolStarted` or `ToolFinished`. Never part of the
    /// main reply.
    AgentEvent {
        index: usize,
        event: Box<EngineEvent>,
    },
    /// A sub-agent (by spawn order) changed status.
    AgentUpdate {
        index: usize,
        status: AgentStatus,
        summary: Option<String>,
    },
    /// A recognised problem (missing CLI, not logged in…). Non-terminal:
    /// the run still ends with `Failed`.
    Diagnosed(EngineProblem),
    /// How full the session's context window is (from `MeasureContext`).
    ContextMeasured(ContextUsage),
    /// The session's history was summarised (from `Compact`).
    Compacted(Compaction),
    /// A side call's answer (from a chore `SessionCommand`).
    Chore(crate::usage::ChoreAnswer),
    /// The agent paused to ask the user something; it resumes on a decision.
    Asked(AgentAsk),
    /// The engine withdrew an ask before the user answered it.
    AskWithdrawn(AskId),
    /// The agent acts on the browser card beside its conversation; the
    /// client answers with `AnswerBrowse`.
    Browse {
        id: crate::browser::BrowseId,
        op: crate::browser::BrowserOp,
    },
    Completed {
        duration_ms: u64,
        cost_usd: Option<f64>,
    },
    /// What kind of failure ends the run; sent just before `Failed`.
    Failure(FailureKind),
    Failed(String),
    Cancelled,
}

impl EngineEvent {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Completed { .. } | Self::Failed(_) | Self::Cancelled)
    }
}
