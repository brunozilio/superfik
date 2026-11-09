//! The models the voice agent runs: which speech recognition checkpoint
//! (NVIDIA Nemotron, streaming), in which language, and which Kokoro voice
//! speaks. Pure: names, download locations and capabilities.
//!
//! Recognition runs the sherpa-onnx int8 exports of NVIDIA's checkpoints.
//! `nemotron-3.5-asr-streaming-0.6b` is multilingual (the target language is
//! given as a prompt) and the only one that understands Portuguese, so it is
//! the default; `nemotron-speech-streaming-en-0.6b` is English only. A smaller
//! chunk size answers sooner and transcribes a little worse.

use serde::{Deserialize, Serialize};

const RELEASES: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download";

/// How much audio the recognizer waits for before each step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Chunk {
    #[serde(rename = "80ms")]
    Ms80,
    #[serde(rename = "160ms")]
    Ms160,
    #[serde(rename = "560ms")]
    Ms560,
    #[serde(rename = "1120ms")]
    Ms1120,
}

impl Chunk {
    pub const ALL: [Self; 4] = [Self::Ms80, Self::Ms160, Self::Ms560, Self::Ms1120];

    /// As the archives spell it (`560ms`).
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Ms80 => "80ms",
            Self::Ms160 => "160ms",
            Self::Ms560 => "560ms",
            Self::Ms1120 => "1120ms",
        }
    }
}

/// The NVIDIA Nemotron streaming checkpoint that recognizes speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "family", content = "chunk", rename_all = "kebab-case")]
pub enum Recognizer {
    /// `nvidia/nemotron-3.5-asr-streaming-0.6b`: multilingual, Portuguese
    /// (Brazil) included.
    Nemotron35(Chunk),
    /// `nvidia/nemotron-speech-streaming-en-0.6b`: English only.
    NemotronEnglish(Chunk),
}

impl Default for Recognizer {
    /// Multilingual, at 560 ms: the trade NVIDIA's card recommends between
    /// latency and accuracy.
    fn default() -> Self {
        Self::Nemotron35(Chunk::Ms560)
    }
}

impl Recognizer {
    pub const ALL: [Self; 8] = [
        Self::Nemotron35(Chunk::Ms80),
        Self::Nemotron35(Chunk::Ms160),
        Self::Nemotron35(Chunk::Ms560),
        Self::Nemotron35(Chunk::Ms1120),
        Self::NemotronEnglish(Chunk::Ms80),
        Self::NemotronEnglish(Chunk::Ms160),
        Self::NemotronEnglish(Chunk::Ms560),
        Self::NemotronEnglish(Chunk::Ms1120),
    ];

    pub const fn chunk(self) -> Chunk {
        match self {
            Self::Nemotron35(chunk) | Self::NemotronEnglish(chunk) => chunk,
        }
    }

    /// The same family at another chunk size.
    pub const fn with_chunk(self, chunk: Chunk) -> Self {
        match self {
            Self::Nemotron35(_) => Self::Nemotron35(chunk),
            Self::NemotronEnglish(_) => Self::NemotronEnglish(chunk),
        }
    }

    /// The Hugging Face name.
    pub const fn checkpoint(self) -> &'static str {
        match self {
            Self::Nemotron35(_) => "nvidia/nemotron-3.5-asr-streaming-0.6b",
            Self::NemotronEnglish(_) => "nvidia/nemotron-speech-streaming-en-0.6b",
        }
    }

    /// A short name for the Settings screen (not translated: names).
    pub const fn label(self) -> &'static str {
        match self {
            Self::Nemotron35(_) => "Nemotron 3.5",
            Self::NemotronEnglish(_) => "Nemotron English",
        }
    }

    /// The folder its archive unpacks into (and the archive's name).
    pub fn folder(self) -> String {
        let chunk = self.chunk().tag();
        match self {
            Self::Nemotron35(_) => format!("sherpa-onnx-nemotron-3.5-asr-streaming-0.6b-{chunk}-int8-2026-06-11"),
            Self::NemotronEnglish(_) => {
                format!("sherpa-onnx-nemotron-speech-streaming-en-0.6b-{chunk}-int8-2026-04-25")
            }
        }
    }

    pub fn url(self) -> String {
        format!("{RELEASES}/asr-models/{}.tar.bz2", self.folder())
    }

    pub const fn understands(self, language: Language) -> bool {
        match self {
            Self::Nemotron35(_) => true,
            Self::NemotronEnglish(_) => matches!(language, Language::English),
        }
    }

    /// What it is told to transcribe (`OnlineStream::set_option
    /// ("language", …)`); `None` for a checkpoint that takes no language.
    pub const fn prompt(self, language: Language) -> Option<&'static str> {
        match self {
            Self::Nemotron35(_) => Some(language.locale()),
            Self::NemotronEnglish(_) => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "pt-BR")]
    PortugueseBrazil,
    #[serde(rename = "en-US")]
    English,
    /// The checkpoint finds out (Nemotron 3.5 only).
    #[serde(rename = "auto")]
    Auto,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::PortugueseBrazil, Self::English, Self::Auto];

    /// The locale Nemotron 3.5 is prompted with.
    pub const fn locale(self) -> &'static str {
        match self {
            Self::PortugueseBrazil => "pt-BR",
            Self::English => "en-US",
            Self::Auto => "auto",
        }
    }
}

/// A Kokoro-82M voice (v1.0, 24 kHz). Kokoro names voices by language and
/// sex: `p` Portuguese (Brazil), `a` American English; `f`/`m`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Voice {
    #[default]
    PmSanta,
    PmAlex,
    PfDora,
    AfHeart,
    AmMichael,
}

impl Voice {
    pub const ALL: [Self; 5] = [Self::PmSanta, Self::PmAlex, Self::PfDora, Self::AfHeart, Self::AmMichael];

    pub const fn name(self) -> &'static str {
        match self {
            Self::PmSanta => "pm_santa",
            Self::PmAlex => "pm_alex",
            Self::PfDora => "pf_dora",
            Self::AfHeart => "af_heart",
            Self::AmMichael => "am_michael",
        }
    }

    /// The speaker id in `kokoro-multi-lang-v1_0`'s `voices.bin`.
    pub const fn speaker(self) -> i32 {
        match self {
            Self::AfHeart => 3,
            Self::AmMichael => 16,
            Self::PfDora => 42,
            Self::PmAlex => 43,
            Self::PmSanta => 44,
        }
    }

    /// The language its words are spelled out in.
    pub const fn speaks(self) -> Spoken {
        match self {
            Self::PmSanta | Self::PmAlex | Self::PfDora => Spoken::Portuguese,
            Self::AfHeart | Self::AmMichael => Spoken::English,
        }
    }
}

/// How text becomes Kokoro's phonemes for a voice: Portuguese through our
/// own rules (`g2p`), English through the lexicon the model ships with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spoken {
    Portuguese,
    English,
}

/// The Kokoro release the voices come from.
pub const KOKORO_FOLDER: &str = "kokoro-multi-lang-v1_0";

/// Where Kokoro is downloaded from (about 330 MB).
pub fn kokoro_url() -> String {
    format!("{RELEASES}/tts-models/{KOKORO_FOLDER}.tar.bz2")
}

/// Silero's voice activity detector (about 2 MB): it tells speech from
/// silence while the microphone waits for the wake word, so the
/// recognizer only works on what was said.
pub const VAD_FILE: &str = "silero_vad.onnx";

pub fn vad_url() -> String {
    format!("{RELEASES}/asr-models/{VAD_FILE}")
}

/// Hz.
pub const KOKORO_RATE: u32 = 24_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_checkpoint_understands_brazilian_portuguese() {
        let recognizer = Recognizer::default();
        assert_eq!(recognizer.checkpoint(), "nvidia/nemotron-3.5-asr-streaming-0.6b");
        assert!(recognizer.understands(Language::PortugueseBrazil));
        assert_eq!(recognizer.prompt(Language::default()), Some("pt-BR"));
        assert_eq!(
            recognizer.url(),
            "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/\
             sherpa-onnx-nemotron-3.5-asr-streaming-0.6b-560ms-int8-2026-06-11.tar.bz2"
        );
    }

    #[test]
    fn the_english_checkpoint_takes_no_language_and_no_portuguese() {
        let english = Recognizer::NemotronEnglish(Chunk::Ms160);
        assert!(!english.understands(Language::PortugueseBrazil));
        assert!(english.understands(Language::English));
        assert_eq!(english.prompt(Language::English), None);
        assert_eq!(english.folder(), "sherpa-onnx-nemotron-speech-streaming-en-0.6b-160ms-int8-2026-04-25");
    }

    #[test]
    fn changing_the_chunk_keeps_the_family() {
        assert_eq!(Recognizer::default().with_chunk(Chunk::Ms80), Recognizer::Nemotron35(Chunk::Ms80));
        assert_eq!(Recognizer::ALL.iter().filter(|r| r.understands(Language::PortugueseBrazil)).count(), 4);
    }

    #[test]
    fn santa_is_the_default_voice_and_speaks_portuguese() {
        assert_eq!(Voice::default().name(), "pm_santa");
        assert_eq!(Voice::default().speaker(), 44);
        assert_eq!(Voice::default().speaks(), Spoken::Portuguese);
    }

    #[test]
    fn choices_keep_their_names_when_saved() {
        let json =
            serde_json::to_string(&(Recognizer::default(), Language::default(), Voice::default())).expect("test");
        assert_eq!(json, r#"[{"family":"nemotron35","chunk":"560ms"},"pt-BR","pm_santa"]"#);
        let back: (Recognizer, Language, Voice) = serde_json::from_str(&json).expect("test");
        assert_eq!(back, (Recognizer::default(), Language::default(), Voice::default()));
    }
}
