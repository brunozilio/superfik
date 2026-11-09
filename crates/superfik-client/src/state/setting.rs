//! One choice made on the Settings screen. Pure.

use super::preferences::{Language, SoundChoice, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Setting {
    Sound(SoundChoice),
    /// Trackpad pulses on or off.
    Haptics(bool),
    Language(Language),
    Theme(Theme),
    /// Vault logins fill pages by themselves as they load, or not.
    FillOnLoad(bool),
    /// Touch ID as the app opens, or not.
    Lock(bool),
    /// The organization's policy (owners and admins, Settings ›
    /// Organization): not a preference, it goes to the server.
    Policy(super::governance::PolicyChoice),
    /// The organization's teams (owners and admins): goes to the server.
    Team(super::teams::TeamChoice),
    /// The voice agent offered (the mic button, `/voice`) or not.
    VoiceEnabled(bool),
    /// How long the recognizer listens before it answers (its chunk).
    VoiceChunk(superfik_voice::Chunk),
    /// The Kokoro voice that answers.
    VoiceSpeaker(superfik_voice::Voice),
    /// The microphone kept open for the wake word, or not.
    WakeEnabled(bool),
    /// The word that wakes the voice agent.
    WakeWord(superfik_voice::WakeWord),
    /// What the voice agent calls the user.
    VoiceAddress(superfik_voice::Address),
    /// How the agent talks while it works.
    OutputStyle(superfik_core::OutputStyle),
}

impl Setting {
    /// Whether it changes what the voice agent's device needs: the models
    /// or the language it hears (the interface's).
    pub const fn reprepares_voice(self) -> bool {
        matches!(self, Self::VoiceChunk(_) | Self::VoiceSpeaker(_) | Self::Language(_))
    }
}
