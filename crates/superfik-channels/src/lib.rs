//! Channels (ADR 0012): the IO behind a channel plugin's accounts.
//!
//! An [`Opener`] links one account (a WhatsApp number, a mailbox) and
//! reports what happens on it as [`ChannelEvent`]s: a QR code to pair, the
//! account linked, a message (in `superfik_core::channel`'s shape, whatever
//! the protocol), the link closed. The [`Channel`] it returns sends. What a
//! message means for the agent, the pace and ceilings of sends, live in
//! `superfik_core::channel`; this crate only moves bytes.
//!
//! [`Recorder`] stands in for a real channel in tests. The WhatsApp adapter
//! (feature `whatsapp`, on by default) runs whatsapp-rust on its own Tokio
//! runtime, so callers stay synchronous like the rest of the backend.

mod address;
#[cfg(feature = "email")]
pub mod email;
mod hook;
#[cfg(feature = "official")]
pub mod http;
#[cfg(feature = "official")]
pub mod instagram;
#[cfg(feature = "official")]
pub mod linkedin;
#[cfg(feature = "official")]
mod meta;
#[cfg(feature = "official")]
mod recent;
mod recorder;
#[cfg(feature = "official")]
pub mod signature;
#[cfg(feature = "whatsapp")]
pub mod whatsapp;
#[cfg(feature = "official")]
pub mod whatsapp_cloud;
#[cfg(feature = "official")]
pub mod x;

use std::path::PathBuf;
use std::sync::Arc;

pub use address::{addressed_to, exchange_of, recipient_of};
pub use hook::{HookAnswer, HookMethod, HookRequest};
pub use recorder::{Recorder, Sent};
use superfik_core::ConnectionId;
use superfik_core::channel::{ChannelKind, Delivery, Media, Message};

/// One account to link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkSpec {
    pub connection: ConnectionId,
    pub kind: ChannelKind,
    /// Where the account keeps its session (keys, the device's identity).
    pub data_dir: PathBuf,
    /// What the member typed to connect it (an address, a password); empty
    /// for a channel paired by QR.
    pub credentials: Credentials,
}

/// An account's secrets, by the plugin's field keys. Never printed.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Credentials(std::collections::BTreeMap<String, String>);

impl Credentials {
    pub fn new(values: std::collections::BTreeMap<String, String>) -> Self {
        Self(values)
    }

    /// The value of `key`, trimmed; `None` when missing or blank.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(|value| value.trim()).filter(|value| !value.is_empty())
    }
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}

/// Something that happened on a linked account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelEvent {
    /// Pair by scanning `code` within `valid_secs` (WhatsApp, Linked devices).
    Qr {
        code: String,
        valid_secs: u64,
    },
    /// The account is linked and connected, as `account` (the number).
    Linked {
        account: String,
    },
    /// A received file, reported just before the message that carries it
    /// (the same `media`): the server keeps it beside the account.
    File {
        message: String,
        media: Media,
        bytes: Bytes,
    },
    Message {
        message: Message,
        delivery: Delivery,
    },
    /// The link ended.
    Closed(CloseReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseReason {
    /// Unlinked from the phone: pairing again needs a new QR.
    LoggedOut,
    Failed(String),
}

/// Where an account's events go. Called on the channel's own threads.
pub type Events = Arc<dyn Fn(ChannelEvent) + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum ChannelError {
    #[error("the account is not connected yet")]
    NotConnected,
    #[error("`{0}` is not an address this channel can send to")]
    Address(String),
    #[error("{0}")]
    Failed(String),
}

/// A file's content. Its `Debug` gives only the length, so a log never
/// carries the file.
#[derive(Clone, PartialEq, Eq)]
pub struct Bytes(pub Vec<u8>);

impl std::fmt::Debug for Bytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bytes({})", self.0.len())
    }
}

/// A file to send: what it is, its content, and the text that goes with it.
#[derive(Debug, Clone, Copy)]
pub struct OutgoingFile<'a> {
    pub media: &'a Media,
    pub bytes: &'a [u8],
    pub caption: &'a str,
}

/// A linked account.
pub trait Channel: Send + Sync {
    /// Sends `text` to the conversation `exchange`; the message's id.
    fn send_text(&self, exchange: &str, text: &str) -> Result<String, ChannelError>;
    /// Sends a file to `exchange`, its caption with it; the message's id.
    fn send_file(&self, _exchange: &str, _file: &OutgoingFile<'_>) -> Result<String, ChannelError> {
        Err(ChannelError::Failed("this channel cannot send files".to_owned()))
    }
    /// Shows "typing…" in `exchange`, where the channel has it.
    fn typing(&self, exchange: &str) -> Result<(), ChannelError>;
    /// A provider's call to the account's webhook: answers a handshake, or
    /// checks the signature and reports what the call carried as events.
    /// Channels that take no webhook refuse every call.
    fn hook(&self, _request: &HookRequest) -> HookAnswer {
        HookAnswer::Refused
    }
    /// Ends the link, keeping the session to reconnect later.
    fn close(&self);
    /// Ends the link and unlinks the device: the session is gone.
    fn unlink(&self);
}

/// Links accounts of one kind of channel.
pub trait Opener: Send + Sync {
    fn kind(&self) -> ChannelKind;
    fn open(&self, spec: &LinkSpec, events: Events) -> Result<Arc<dyn Channel>, ChannelError>;
}
