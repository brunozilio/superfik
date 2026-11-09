//! What the reducer asks of the voice device and what the device reports.
//! Pure vocabulary; the device itself is `native::LocalVoice` (or a
//! stand-in).

use serde::{Deserialize, Serialize};

use crate::{Language, Recognizer, Voice};

/// The voice agent's settings (Settings › Voice).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VoicePrefs {
    /// Which Nemotron checkpoint listens.
    pub recognizer: Recognizer,
    /// What it listens for.
    pub language: Language,
    /// Which Kokoro voice answers.
    pub voice: Voice,
}

impl VoicePrefs {
    /// The language the recognizer is told; one it does not understand
    /// falls back to the one it does (the English checkpoint hears English).
    pub fn heard_language(self) -> Language {
        if self.recognizer.understands(self.language) { self.language } else { Language::English }
    }
}

/// A request to the device.
#[derive(Debug, Clone, PartialEq)]
pub enum VoiceCall {
    /// Have these models on disk and loaded; answered by `Preparing` (while
    /// downloading), then `Ready` or `Failed`.
    Prepare(VoicePrefs),
    /// Open the microphone and transcribe; answered by `Heard`.
    Listen(VoicePrefs),
    /// Keep the microphone open for the wake word only: what is said is
    /// transcribed a phrase at a time and dropped unless it holds `word`,
    /// answered by `Woke`. `Listen` and `Stop` end it.
    Watch { prefs: VoicePrefs, word: crate::WakeWord },
    /// The user is done talking (left ⌘ let go): transcribe what is left
    /// at once and report it as `Heard` with `ended`; the microphone stays
    /// open until `Stop`.
    Finish,
    /// Stop transcribing (the microphone closes).
    Stop,
    /// Say one sentence, after those already queued; `Spoken` once the
    /// queue is empty.
    Speak { text: String, voice: Voice },
    /// Stop speaking at once and drop what was queued.
    Hush,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelKind {
    Recognizer,
    Speech,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceProblem {
    /// No input device, or the user refused the microphone.
    NoMicrophone(String),
    /// A model could not be downloaded or unpacked.
    Download(String),
    /// A model is on disk but would not load.
    Model(String),
}

impl std::fmt::Display for VoiceProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoMicrophone(why) => write!(f, "microphone: {why}"),
            Self::Download(why) => write!(f, "download: {why}"),
            Self::Model(why) => write!(f, "model: {why}"),
        }
    }
}

impl std::error::Error for VoiceProblem {}

/// A report from the device.
#[derive(Debug, Clone, PartialEq)]
pub enum VoiceEvent {
    /// Downloading `kind`: `fraction` done (0 to 1).
    Preparing {
        kind: ModelKind,
        fraction: f32,
    },
    Ready,
    /// What the user said so far; `ended` once they paused (an endpoint):
    /// the next words start a new utterance.
    Heard {
        text: String,
        ended: bool,
    },
    /// The wake word was said; `rest` is what followed it in the same
    /// phrase (empty when it was said alone).
    Woke {
        rest: String,
    },
    /// The speech queue drained.
    Spoken,
    Failed(VoiceProblem),
}

/// The microphone, the models and the speakers, as the shell drives them.
pub trait VoiceDevice: Send {
    fn call(&self, call: VoiceCall);
    /// Reports since the last poll, oldest first.
    fn poll(&self) -> Vec<VoiceEvent>;
}

/// A device that cannot: every `Prepare`, `Listen` and `Watch` is answered
/// by `Failed` on the next poll (a build or a platform without voice), so
/// the caller does not wait for a `Ready` that never comes.
#[derive(Debug, Default)]
pub struct NoVoice {
    failures: std::sync::Mutex<Vec<VoiceEvent>>,
}

impl VoiceDevice for NoVoice {
    fn call(&self, call: VoiceCall) {
        if matches!(call, VoiceCall::Prepare(_) | VoiceCall::Listen(_) | VoiceCall::Watch { .. }) {
            let problem = VoiceProblem::Model("this build has no voice".into());
            self.failures.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(VoiceEvent::Failed(problem));
        }
    }

    fn poll(&self) -> Vec<VoiceEvent> {
        std::mem::take(&mut *self.failures.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
    }
}

/// Remembers the calls and answers with what a test queues.
#[derive(Debug, Default, Clone)]
pub struct Recorder {
    calls: std::sync::Arc<std::sync::Mutex<Vec<VoiceCall>>>,
    events: std::sync::Arc<std::sync::Mutex<Vec<VoiceEvent>>>,
}

impl Recorder {
    pub fn calls(&self) -> Vec<VoiceCall> {
        self.calls.lock().map(|c| c.clone()).unwrap_or_default()
    }

    pub fn report(&self, event: VoiceEvent) {
        if let Ok(mut events) = self.events.lock() {
            events.push(event);
        }
    }
}

impl VoiceDevice for Recorder {
    fn call(&self, call: VoiceCall) {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push(call);
        }
    }

    fn poll(&self) -> Vec<VoiceEvent> {
        self.events.lock().map(|mut e| std::mem::take(&mut *e)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Chunk;

    #[test]
    fn the_english_checkpoint_hears_english_whatever_was_chosen() {
        let prefs = VoicePrefs { recognizer: Recognizer::NemotronEnglish(Chunk::Ms560), ..VoicePrefs::default() };
        assert_eq!(prefs.heard_language(), Language::English);
        assert_eq!(VoicePrefs::default().heard_language(), Language::PortugueseBrazil);
    }

    #[test]
    fn no_voice_answers_every_prepare_listen_and_watch_with_a_failure() {
        let device = NoVoice::default();
        let prefs = VoicePrefs::default();
        device.call(VoiceCall::Prepare(prefs));
        device.call(VoiceCall::Listen(prefs));
        device.call(VoiceCall::Watch { prefs, word: crate::WakeWord::default() });
        device.call(VoiceCall::Stop);
        let events = device.poll();
        assert_eq!(events.len(), 3, "{events:?}");
        assert!(events.iter().all(|e| matches!(e, VoiceEvent::Failed(_))));
        assert!(device.poll().is_empty(), "reported once");
    }

    #[test]
    fn missing_fields_take_their_defaults() {
        let prefs: VoicePrefs = serde_json::from_str(r#"{"voice":"pf_dora"}"#).expect("test");
        assert_eq!(prefs, VoicePrefs { voice: Voice::PfDora, ..VoicePrefs::default() });
    }
}
