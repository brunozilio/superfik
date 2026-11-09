//! Channels (ADR 0012): where a product talks to people outside the
//! organization (WhatsApp, e-mail, Instagram, X, LinkedIn). A channel is a
//! plugin capability; each number, mailbox or handle is a connection. This
//! module holds what every channel means, apart from any protocol: the
//! shape of a message, the pace and ceilings of a number's sends (`pace`,
//! `limits`; each kind's own in `kind`) and
//! which incoming messages wake the agent (`Exchange`).
//!
//! Times are unix milliseconds.

mod book;
mod kind;
pub mod limits;
pub mod media;
pub mod pace;
mod tool;

pub use book::{ChannelBook, Draft, Thread};
pub use media::{Attachment, MAX_MEDIA_BYTES};
pub use tool::*;

pub use kind::{ChannelKind, MAX_CHANNEL_HOOK_BYTES};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Image,
    Audio,
    Video,
    Document,
}

/// A file a message carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Media {
    pub kind: MediaKind,
    #[serde(default)]
    pub mime_type: Option<String>,
    /// What the sender called it, for documents.
    #[serde(default)]
    pub filename: Option<String>,
    /// Its size in bytes, when known.
    #[serde(default)]
    pub size: Option<u64>,
    /// Where the server kept it, once received; `None` when it could not
    /// be (too large, or the channel failed to fetch it).
    #[serde(default)]
    pub file: Option<std::path::PathBuf>,
}

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The person outside the organization.
    Contact,
    /// Superfik's agent, through the channel's tools (its echo coming back).
    Agent,
    /// Someone of the organization, from the phone or the mail client.
    Member,
}

/// A message on a channel, whatever the protocol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    /// The conversation: a contact's number or address, or a group.
    pub exchange: String,
    #[serde(default)]
    pub is_group: bool,
    /// The sender's number or address, when known.
    #[serde(default)]
    pub sender: Option<String>,
    /// The name the sender gave themselves; never set on the number's own.
    #[serde(default)]
    pub sender_name: Option<String>,
    /// The text, or a file's caption.
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub media: Option<Media>,
    /// In a group: the number was mentioned, or the message answers one of its own.
    #[serde(default)]
    pub mentioned_me: bool,
    #[serde(default)]
    pub reply_to_me: bool,
    pub at: i64,
    pub source: Source,
}

/// Where a channel account's link stands, as the member sees it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum LinkStatus {
    #[default]
    Opening,
    /// Scan `qr` with the phone (WhatsApp › Linked devices) to pair.
    Pairing {
        qr: String,
    },
    /// Connected as `account` (the number, address or handle).
    Linked {
        account: String,
        /// The server path the provider's webhook calls
        /// (`/hooks/channels/<connection>`), for channels that take one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hook: Option<String>,
    },
    /// Unlinked from the phone: pairing again needs a new QR.
    LoggedOut,
    Failed {
        reason: String,
    },
}

/// How a message reached the channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// As it was sent.
    Live,
    /// Queued while the channel was offline, or history delivered again.
    Backlog,
}

/// Whether a message arriving as `delivery` is news: a live one always; a
/// backlog one only when written since the channel went offline (history
/// delivered again is not).
pub fn is_news(delivery: Delivery, at: i64, offline_since: Option<i64>) -> bool {
    match delivery {
        Delivery::Live => true,
        Delivery::Backlog => offline_since.is_some_and(|since| at >= since),
    }
}

/// How long the agent stays out of a conversation after a member answers
/// it themselves: two hours.
pub const PAUSE_MS: i64 = 120 * 60_000;

/// What a message means for the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The agent should answer it.
    Answer,
    /// Kept in the history only: the agent's own echo, a group message not
    /// meant for the number, or a contact writing while a member has the
    /// conversation.
    Keep,
}

/// One conversation's state, as the agent's turn depends on it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exchange {
    pub id: String,
    /// The agent stays out until then: a member answered from the phone.
    #[serde(default)]
    pub paused_until: Option<i64>,
    /// The last message, any side.
    #[serde(default)]
    pub last_at: Option<i64>,
}

impl Exchange {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), ..Self::default() }
    }

    /// Notes `message` and says what it means. A member's message pauses
    /// the agent for `pause_ms` from its own time (only ever later); a
    /// contact's wakes the agent unless the conversation is paused, or it
    /// is a group message that neither mentions nor answers the number.
    pub fn observe(&mut self, message: &Message, pause_ms: i64) -> Verdict {
        self.last_at = Some(self.last_at.map_or(message.at, |last| last.max(message.at)));
        match message.source {
            Source::Agent => Verdict::Keep,
            Source::Member => {
                let until = message.at + pause_ms;
                self.paused_until = Some(self.paused_until.map_or(until, |paused| paused.max(until)));
                Verdict::Keep
            }
            Source::Contact => {
                let paused = self.paused_until.is_some_and(|until| message.at < until);
                let meant = !message.is_group || message.mentioned_me || message.reply_to_me;
                if paused || !meant { Verdict::Keep } else { Verdict::Answer }
            }
        }
    }
}

#[cfg(test)]
mod tests;
