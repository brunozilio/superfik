//! Routines: runs started without a human prompt (ADR 0012).
//!
//! A routine belongs to its project, private to its owner, like notes. It
//! fires on its `Schedule` (or at once, when asked to run now); each firing
//! is one run whose outcome is kept as a `Report` for the operations inbox.
//! Its `Autonomy` decides how far the run may act alone. Time is passed in,
//! so every rule here is pure.

mod schedule;

use serde::{Deserialize, Serialize};

use crate::{Connection, PermissionMode, RunId};

pub use prompt::Cause;
pub use schedule::*;
pub use template::Template;
pub use webhook::{MAX_WEBHOOK_BYTES, WebhookId, WebhookLimit, WebhookToken};

mod prompt;
mod template;
pub mod webhook;

/// Longest brief kept, in characters.
pub const MAX_BRIEF_CHARS: usize = 8_000;
/// Longest report text kept, in characters.
pub const MAX_REPORT_CHARS: usize = 16_000;
/// Reports kept per project, newest first; older ones are dropped.
pub const MAX_REPORTS: usize = 200;

/// A routine's number within its project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RoutineId(pub u32);

/// How far a routine may act on its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Autonomy {
    /// Read-only: the run proposes, a member decides.
    #[default]
    Draft,
    /// Edits go through; anything that would ask is refused.
    Bounded,
    /// Never asks.
    Auto,
}

impl Autonomy {
    pub const ALL: [Autonomy; 3] = [Self::Draft, Self::Bounded, Self::Auto];

    /// The permission mode a firing runs in (the policy may lower it).
    pub const fn mode(self) -> PermissionMode {
        match self {
            Self::Draft => PermissionMode::Plan,
            Self::Bounded => PermissionMode::AcceptEdits,
            Self::Auto => PermissionMode::Bypass,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Routine {
    pub id: RoutineId,
    pub name: String,
    /// What the agent is asked to do each time.
    pub brief: String,
    pub schedule: Schedule,
    #[serde(default)]
    pub autonomy: Autonomy,
    /// The model id to run with; `None`: the engine's default.
    #[serde(default)]
    pub model: Option<String>,
    /// The plugin accounts its runs may use (Sentry, Linear, GitHub…).
    #[serde(default)]
    pub connections: Vec<Connection>,
    /// Also fires for each message one of its channel accounts receives
    /// that the agent should answer, besides its schedule.
    #[serde(default)]
    pub answers: bool,
    /// Also fires when its webhook is called; its token is kept apart, by
    /// the server, never in the book.
    #[serde(default)]
    pub webhook: Option<WebhookId>,
    pub enabled: bool,
    /// Unix seconds of the next firing; `None` while disabled.
    #[serde(default)]
    pub next_run: Option<i64>,
    #[serde(default)]
    pub last_run: Option<i64>,
}

impl Routine {
    /// Its runs may change files, so each works on a branch of its own in
    /// a separate worktree, never in the member's checkout.
    pub fn works_apart(&self) -> bool {
        self.autonomy != Autonomy::Draft
    }

    /// The branch a firing at `unix` works on: `routine/<name>-<date>-<time>`
    /// (UTC), unique per minute.
    pub fn branch(&self, unix: i64) -> String {
        let (year, month, day) = crate::days::civil(unix.div_euclid(86_400));
        let minute = unix.rem_euclid(86_400) / 60;
        // Git takes any letter, but branch names travel: keep them ASCII.
        let ascii: String = self.name.chars().filter(char::is_ascii).collect();
        let name = crate::note::slug(&ascii);
        let name = if name.is_empty() { self.id.0.to_string() } else { name };
        format!("routine/{name}-{year:04}{month:02}{day:02}-{:02}{:02}", minute / 60, minute % 60)
    }

    /// Whether it answers the messages `connection` receives.
    pub fn listens_to(&self, connection: crate::ConnectionId) -> bool {
        self.enabled && self.answers && self.connections.iter().any(|c| c.id == connection)
    }
}

/// The message that started a firing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incoming {
    /// The account, as the member reads it (`WhatsApp · support`).
    pub channel: String,
    pub exchange: String,
    pub from: Option<String>,
    pub text: String,
}

/// How a firing ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "detail", rename_all = "snake_case")]
pub enum Ending {
    Completed,
    Failed(String),
    Cancelled,
}

/// One firing of a routine, as the operations inbox lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub routine: RoutineId,
    pub run: RunId,
    pub started: i64,
    #[serde(default)]
    pub finished: Option<i64>,
    /// `None` while the run is going.
    #[serde(default)]
    pub ending: Option<Ending>,
    /// The agent's final reply.
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub cost_usd: f64,
    /// A member has opened it.
    #[serde(default)]
    pub read: bool,
    /// The branch its changes are on, when it worked apart.
    #[serde(default)]
    pub branch: Option<String>,
    /// The conversation whose message started it, if one did.
    #[serde(default)]
    pub exchange: Option<String>,
}

impl Report {
    /// Where the agent said it stands, from its closing `result:`,
    /// `needs input:` or `failed:` line.
    pub fn signal(&self) -> Option<crate::job::JobSignal> {
        crate::job::JobSignal::find(&self.text)
    }

    pub fn is_running(&self) -> bool {
        self.ending.is_none()
    }
}

/// The fields a member sets on a routine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineDraft {
    pub name: String,
    pub brief: String,
    pub schedule: Schedule,
    #[serde(default)]
    pub autonomy: Autonomy,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub connections: Vec<Connection>,
    #[serde(default)]
    pub answers: bool,
}

/// A change to a project's routines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum RoutineEdit {
    Create {
        draft: RoutineDraft,
    },
    Revise {
        id: RoutineId,
        draft: RoutineDraft,
    },
    Enable {
        id: RoutineId,
        enabled: bool,
    },
    /// Fires it as soon as the server looks (it stays on its schedule).
    RunNow {
        id: RoutineId,
    },
    /// Gives it a webhook address, or takes it away. Turned on again, it
    /// gets a new address (and the server a new token).
    Webhook {
        id: RoutineId,
        on: bool,
    },
    Delete {
        id: RoutineId,
    },
    /// Marks a firing's report read.
    Read {
        run: RunId,
    },
}

/// What applying edits did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub created: Vec<RoutineId>,
    pub changed: Vec<RoutineId>,
    pub refused: Vec<RoutineId>,
}

/// One project's routines and their reports: what a store keeps.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RoutineBook {
    #[serde(default)]
    pub next: u32,
    #[serde(default)]
    pub routines: Vec<Routine>,
    /// Newest first.
    #[serde(default)]
    pub reports: Vec<Report>,
}

mod book;
mod policy;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_answers;
#[cfg(test)]
mod tests_webhook;
