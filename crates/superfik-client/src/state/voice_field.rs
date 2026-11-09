//! Writing in Settings › Voice: the wake word and what the agent calls the
//! user. The field edits a copy; Enter, another field, another pane or
//! closing Settings keeps it, Escape drops it. An emptied one goes back to
//! its default. Pure.

use superfik_ui::TextEdit;
use superfik_voice::{Address, WakeWord};

use super::{EditKey, Effect, Session, Setting};

/// A value written in place in Settings › Voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceField {
    /// The word that wakes the voice agent.
    WakeWord,
    /// What the voice agent calls the user.
    Address,
}

#[derive(Debug, Clone, PartialEq)]
pub enum VoiceFieldAction {
    /// A click on a field: write in it.
    Focus(VoiceField),
    Edit(EditKey),
    /// Enter: keep what was written.
    Save,
    /// Escape: leave the value as it was.
    Cancel,
}

impl Session {
    pub(super) fn voice_field(&mut self, action: VoiceFieldAction) -> Vec<Effect> {
        match action {
            VoiceFieldAction::Focus(field) => {
                if self.voice_field_edit.as_ref().is_some_and(|(open, _)| *open == field) {
                    return Vec::new();
                }
                let effects = self.keep_voice_field();
                let value = match field {
                    VoiceField::WakeWord => self.preferences.wake.word.as_str(),
                    VoiceField::Address => self.preferences.voice_address.as_str(),
                };
                self.voice_field_edit = Some((field, TextEdit::new(value)));
                effects
            }
            VoiceFieldAction::Edit(key) => {
                if let Some((_, edit)) = &mut self.voice_field_edit {
                    super::composer::apply_key(edit, key);
                }
                Vec::new()
            }
            VoiceFieldAction::Save => self.keep_voice_field(),
            VoiceFieldAction::Cancel => {
                self.voice_field_edit = None;
                Vec::new()
            }
        }
    }

    /// Keeps the value being written, if any.
    pub(super) fn keep_voice_field(&mut self) -> Vec<Effect> {
        let Some((field, edit)) = self.voice_field_edit.take() else { return Vec::new() };
        let setting = match field {
            VoiceField::WakeWord => Setting::WakeWord(WakeWord::new(edit.text()).unwrap_or_default()),
            VoiceField::Address => Setting::VoiceAddress(Address::new(edit.text()).unwrap_or_default()),
        };
        self.choose_setting(setting)
    }
}
