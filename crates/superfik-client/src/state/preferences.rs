//! User preferences shown on the Settings screen. Pure; persisted by the
//! shell through `Effect::Persist`.

use serde::{Deserialize, Serialize};
use superfik_sound::{PackId, SoundPrefs};
use superfik_voice::{Recognizer, VoicePrefs, WakePrefs};

pub use superfik_i18n::Language;

use super::{Effect, Session};

/// Colour theme: follow the system, or always light or dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::System, Theme::Light, Theme::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Theme::System => "System",
            Theme::Light => "Light",
            Theme::Dark => "Dark",
        }
    }

    /// The appearance to paint with when the system shows `system`.
    pub fn resolve(self, system: Appearance) -> Appearance {
        match self {
            Theme::System => system,
            Theme::Light => Appearance::Light,
            Theme::Dark => Appearance::Dark,
        }
    }
}

/// Light or dark, as the OS reports it or a theme resolves to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Appearance {
    Light,
    #[default]
    Dark,
}

/// The sound choices: off, or one of the packs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundChoice {
    Off,
    Pack(PackId),
}

impl SoundChoice {
    pub fn label(self) -> &'static str {
        match self {
            SoundChoice::Off => "Off",
            SoundChoice::Pack(PackId::Piano) => "Piano",
            SoundChoice::Pack(PackId::Sine) => "Sine",
        }
    }

    pub fn of(prefs: SoundPrefs) -> Self {
        if prefs.enabled { SoundChoice::Pack(prefs.pack) } else { SoundChoice::Off }
    }

    /// The prefs after choosing this row; turning sound off keeps the pack.
    pub fn apply(self, prefs: SoundPrefs) -> SoundPrefs {
        match self {
            SoundChoice::Off => SoundPrefs { enabled: false, ..prefs },
            SoundChoice::Pack(pack) => SoundPrefs { enabled: true, pack },
        }
    }
}

pub use super::setting::Setting;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub sound: SoundPrefs,
    /// Trackpad pulses for gestures; on unless turned off.
    pub haptics: bool,
    pub language: Language,
    pub theme: Theme,
    /// The browser whose logins new sessions start with, once imported
    /// (Settings › Browser).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logins: Option<superfik_browser::import::BrowserKind>,
    /// A page that loads with exactly one vault login for it (or the one
    /// last used there) takes it by itself; on unless turned off.
    pub fill_on_load: bool,
    /// The voice agent's models: Nemotron 3.5 at 560 ms, answered by
    /// Kokoro's pm_santa, unless changed. What the device gets is
    /// `voice_prefs`.
    pub voice: superfik_voice::VoicePrefs,
    /// The voice agent is offered (the mic button, `/voice`); on unless
    /// turned off.
    pub voice_enabled: bool,
    /// The wake word ("Piratinha"): off unless turned on, since it keeps
    /// the microphone open.
    pub wake: superfik_voice::WakePrefs,
    /// What the voice agent calls the user ("Capitão" unless changed).
    pub voice_address: superfik_voice::Address,
    /// How the agent talks while it works (Settings › General); every
    /// prompt carries it.
    pub output_style: superfik_core::OutputStyle,
    /// The app asks for Touch ID as it opens; off unless turned on
    /// (Settings › General, only where the system can unlock:
    /// `Session::offers_lock`, macOS today).
    pub lock: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            sound: SoundPrefs::default(),
            haptics: true,
            language: Language::default(),
            theme: Theme::default(),
            logins: None,
            fill_on_load: true,
            voice: superfik_voice::VoicePrefs::default(),
            voice_enabled: true,
            wake: superfik_voice::WakePrefs::default(),
            voice_address: superfik_voice::Address::default(),
            output_style: superfik_core::OutputStyle::Default,
            lock: false,
        }
    }
}

/// The language the voice agent hears for an interface language.
fn heard(language: Language) -> superfik_voice::Language {
    match language {
        Language::English => superfik_voice::Language::English,
        Language::Portuguese => superfik_voice::Language::PortugueseBrazil,
    }
}

impl Preferences {
    pub fn with(self, setting: Setting) -> Self {
        match setting {
            Setting::Sound(choice) => Self { sound: choice.apply(self.sound), ..self },
            Setting::Haptics(haptics) => Self { haptics, ..self },
            Setting::Language(language) => Self { language, ..self },
            Setting::Theme(theme) => Self { theme, ..self },
            Setting::FillOnLoad(fill_on_load) => Self { fill_on_load, ..self },
            Setting::Lock(lock) => Self { lock, ..self },
            Setting::VoiceEnabled(voice_enabled) => Self { voice_enabled, ..self },
            Setting::VoiceChunk(chunk) => {
                let recognizer = Recognizer::Nemotron35(chunk);
                Self { voice: VoicePrefs { recognizer, ..self.voice }, ..self }
            }
            Setting::VoiceSpeaker(voice) => Self { voice: VoicePrefs { voice, ..self.voice }, ..self },
            Setting::WakeEnabled(enabled) => Self { wake: WakePrefs { enabled, ..self.wake }, ..self },
            Setting::WakeWord(word) => Self { wake: WakePrefs { word, ..self.wake }, ..self },
            Setting::VoiceAddress(voice_address) => Self { voice_address, ..self },
            Setting::OutputStyle(output_style) => Self { output_style, ..self },
            Setting::Policy(_) | Setting::Team(_) => self,
        }
    }

    /// What the voice agent's device runs with: Nemotron 3.5 at the chosen
    /// chunk (a checkpoint saved by an earlier version keeps its chunk),
    /// hearing the interface's language, answered by the chosen voice.
    pub fn voice_prefs(self) -> VoicePrefs {
        VoicePrefs {
            recognizer: Recognizer::Nemotron35(self.voice.recognizer.chunk()),
            language: heard(self.language),
            voice: self.voice.voice,
        }
    }

    /// Whether `setting` is the current value of its field.
    pub fn is_current(self, setting: Setting) -> bool {
        match setting {
            Setting::Sound(choice) => SoundChoice::of(self.sound) == choice,
            Setting::Haptics(haptics) => self.haptics == haptics,
            Setting::Language(language) => self.language == language,
            Setting::Theme(theme) => self.theme == theme,
            Setting::FillOnLoad(fill_on_load) => self.fill_on_load == fill_on_load,
            Setting::Lock(lock) => self.lock == lock,
            Setting::VoiceEnabled(on) => self.voice_enabled == on,
            Setting::VoiceChunk(chunk) => self.voice.recognizer.chunk() == chunk,
            Setting::VoiceSpeaker(voice) => self.voice.voice == voice,
            Setting::WakeEnabled(enabled) => self.wake.enabled == enabled,
            Setting::WakeWord(word) => self.wake.word == word,
            Setting::VoiceAddress(address) => self.voice_address == address,
            Setting::OutputStyle(style) => self.output_style == style,
            Setting::Policy(_) | Setting::Team(_) => false,
        }
    }
}

impl Session {
    /// The interface strings in the chosen language.
    pub fn strings(&self) -> superfik_i18n::Strings {
        superfik_i18n::Strings::new(self.preferences.language)
    }

    pub(super) fn choose_setting(&mut self, setting: Setting) -> Vec<Effect> {
        match setting {
            Setting::Policy(choice) => return self.choose_policy(choice),
            Setting::Team(choice) => return self.choose_team(choice),
            // Nothing here could unlock it.
            Setting::Lock(true) if !self.offers_lock() => return Vec::new(),
            _ => {}
        }
        let next = self.preferences.with(setting);
        if next == self.preferences {
            return Vec::new();
        }
        self.preferences = next;
        let mut effects = vec![Effect::Persist];
        effects.extend(self.voice_preferences_changed(setting));
        effects
    }

    /// The appearance the window paints with now.
    pub fn appearance(&self) -> Appearance {
        self.preferences.theme.resolve(self.system_appearance)
    }
}

#[cfg(test)]
mod tests;
