//! Values typed in place on the Settings screen (`rows::Control::Field`).

use crate::state::ServerField;

/// A value typed in place on the Settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The word that wakes the voice agent (Settings › Voice).
    WakeWord,
    /// What the voice agent calls the user (Settings › Voice).
    VoiceAddress,
    /// A value of Settings › Server.
    Server(ServerField),
}

impl Field {
    /// What the empty field shows.
    pub fn placeholder(self) -> &'static str {
        match self {
            Field::WakeWord => superfik_voice::WakeWord::DEFAULT,
            Field::VoiceAddress => superfik_voice::Address::DEFAULT,
            Field::Server(field) => field.placeholder(),
        }
    }

    /// Whether what is typed is hidden (passwords, codes, keys).
    pub fn secret(self) -> bool {
        matches!(self, Field::Server(field) if field.secret())
    }

    /// The voice setting it writes, when it is one.
    pub fn voice_field(self) -> Option<crate::state::VoiceField> {
        match self {
            Field::WakeWord => Some(crate::state::VoiceField::WakeWord),
            Field::VoiceAddress => Some(crate::state::VoiceField::Address),
            Field::Server(_) => None,
        }
    }
}
