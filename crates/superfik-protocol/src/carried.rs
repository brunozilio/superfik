//! Small shapes some `ServerEvent`s carry.

use serde::{Deserialize, Serialize};
use superfik_core::SessionRecord;

/// A session another member shared: who started it, and the session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedSession {
    pub owner: superfik_core::UserId,
    pub owner_name: String,
    pub session: SessionRecord,
}

/// How a server is reached and what it sends with, as its owners and
/// admins see it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerSettings {
    /// Where users reach it (`superfik.acme.io`), when set.
    pub domain: Option<String>,
    /// Whether a Resend API key is kept (the key itself never leaves it).
    pub resend_key: bool,
}

/// What one member spent on models in a month, and in how many runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemberUsage {
    pub user: superfik_core::UserId,
    pub name: String,
    pub month: String,
    pub cost_usd: f64,
    pub runs: u32,
}

/// A member with a session on screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Viewer {
    pub user: superfik_core::UserId,
    pub name: String,
    pub session: superfik_core::ConversationId,
}

/// What became of the client's link to its server (`ServerEvent::Link`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkState {
    /// The connection dropped; the client is trying again.
    Lost,
    /// Connected again, greeted anew.
    Restored,
    /// The server no longer takes this sign-in: signing in again is the
    /// only way back.
    SignedOut,
}
