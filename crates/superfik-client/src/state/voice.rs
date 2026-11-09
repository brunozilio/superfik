//! The voice agent: the user speaks, the words fill the composer as they
//! are heard and go out as a prompt when the user pauses; the reply is said
//! sentence by sentence as it streams in; once it is all said, the agent
//! listens again. Half duplex: the microphone is closed while the agent
//! thinks and speaks, so it never hears itself.
//!
//! The rules are here; the device (`superfik_voice::VoiceDevice`) only
//! listens, speaks and reports. `Effect::Voice` carries the calls,
//! `Action::Voice(VoiceAction::Device(_))` the reports.

use superfik_core::ConversationId;
use superfik_voice::{ModelKind, Sentences, VoiceCall, VoiceEvent, VoiceProblem};

use super::{Effect, Session};

/// Where the voice agent is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum VoicePhase {
    #[default]
    Off,
    /// Fetching or loading the models: how far (0 to 1).
    Preparing(f32),
    /// The microphone is open for the wake word only (`state/wake.rs`).
    Watching,
    /// The microphone is open.
    Listening,
    /// The prompt went out; nothing to say yet.
    Waiting,
    /// Saying the reply.
    Speaking,
}

#[derive(Debug, Clone)]
pub enum VoiceAction {
    /// The mic button, `/voice`: turn the voice agent on or off.
    Toggle,
    /// The device reported.
    Device(VoiceEvent),
    /// Left ⌘ held alone: talk while it is held (`state/push_to_talk.rs`).
    HoldTalk,
    /// Left ⌘ let go: send what was said.
    ReleaseTalk,
    /// Another key while talking: it was a shortcut after all.
    DropTalk,
}

#[derive(Debug, Clone, Default)]
pub struct VoiceState {
    pub phase: VoicePhase,
    /// The conversation whose reply is being said.
    pub(super) conversation: Option<ConversationId>,
    /// What the composer held when listening began; what is heard goes
    /// after it.
    pub(super) draft: String,
    /// The reply, cut into sentences as it arrives.
    pub(super) reply: Sentences,
    /// The run ended: listen again once everything is said.
    pub(super) replied: bool,
    /// Sentences went to the speakers and were not all said yet.
    pub(super) speaking: bool,
    /// Where the models being prepared lead.
    pub(super) goal: Goal,
    /// The wake word started this conversation: silence ends it.
    pub(super) woken: bool,
    /// When words were last heard (or listening began), once a report
    /// told the time.
    pub(super) heard_at: Option<f64>,
    /// Words of an unfinished utterance are in the composer.
    pub(super) partial: bool,
    /// Left ⌘ started this conversation (one message, then off).
    pub(super) push: Push,
    /// Words were heard since left ⌘ went down.
    pub(super) said: bool,
}

/// A conversation started by holding left ⌘.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Push {
    #[default]
    No,
    /// Still held: pauses do not send.
    Held,
    /// Let go: the last words are on their way, then it sends.
    Released,
}

/// What preparing the models is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Goal {
    /// A conversation (the mic button, `/voice`).
    #[default]
    Talk,
    /// Watching for the wake word.
    Watch,
}

impl VoiceState {
    /// Whether a conversation is on (the mic button lit): watching for the
    /// wake word, or preparing for it, is not.
    pub fn is_on(&self) -> bool {
        match self.phase {
            VoicePhase::Off | VoicePhase::Watching => false,
            VoicePhase::Preparing(_) => self.goal == Goal::Talk,
            VoicePhase::Listening | VoicePhase::Waiting | VoicePhase::Speaking => true,
        }
    }

    /// Whether the microphone is kept for the wake word (or about to be).
    pub fn is_watching(&self) -> bool {
        match self.phase {
            VoicePhase::Watching => true,
            VoicePhase::Preparing(_) => self.goal == Goal::Watch,
            _ => false,
        }
    }
}

/// Recognizer and speech downloads, weighted by their size.
const RECOGNIZER_SHARE: f32 = 0.66;

impl Session {
    pub(super) fn voice(&mut self, action: VoiceAction, now: f64) -> Vec<Effect> {
        match action {
            VoiceAction::Toggle => self.toggle_voice(),
            VoiceAction::Device(event) => self.voice_device(event, now),
            VoiceAction::HoldTalk => self.hold_talk(),
            VoiceAction::ReleaseTalk => self.release_talk(),
            VoiceAction::DropTalk => self.drop_talk(),
        }
    }

    /// Whether the voice agent is offered: the platform has one and it was
    /// not turned off in Settings › Voice.
    pub fn offers_voice(&self) -> bool {
        self.platform.voice && self.preferences.voice_enabled
    }

    /// Turns the voice agent on (fetching its models first) or off.
    pub(super) fn toggle_voice(&mut self) -> Vec<Effect> {
        if self.voice.is_on() {
            return self.stop_voice();
        }
        if !self.offers_voice() {
            return Vec::new();
        }
        self.voice = VoiceState { phase: VoicePhase::Preparing(0.0), ..VoiceState::default() };
        vec![Effect::Voice(VoiceCall::Prepare(self.preferences.voice_prefs()))]
    }

    fn voice_device(&mut self, event: VoiceEvent, now: f64) -> Vec<Effect> {
        match event {
            VoiceEvent::Preparing { kind, fraction } if matches!(self.voice.phase, VoicePhase::Preparing(_)) => {
                let done = match kind {
                    ModelKind::Recognizer => fraction * RECOGNIZER_SHARE,
                    ModelKind::Speech => RECOGNIZER_SHARE + fraction * (1.0 - RECOGNIZER_SHARE),
                };
                self.voice.phase = VoicePhase::Preparing(done.clamp(0.0, 1.0));
                Vec::new()
            }
            VoiceEvent::Ready if matches!(self.voice.phase, VoicePhase::Preparing(_)) => match self.voice.goal {
                Goal::Talk => self.listen(),
                Goal::Watch => self.watch(),
            },
            VoiceEvent::Heard { text, ended } if self.voice.phase == VoicePhase::Listening => {
                if self.voice.push != Push::No {
                    return self.push_heard(&text, ended, now);
                }
                if self.fell_quiet(&text, now) {
                    return self.stop_voice();
                }
                let silent = text.trim().is_empty();
                // A pause with nothing said, and nothing shown to take back.
                if silent && ended && !self.voice.partial {
                    return Vec::new();
                }
                self.voice.partial = !silent && !ended;
                self.heard(&text, ended, now)
            }
            VoiceEvent::Woke { rest } => self.woke(&rest, now),
            VoiceEvent::Spoken if self.voice.is_on() => {
                self.voice.speaking = false;
                if self.voice.replied { self.after_reply() } else { Vec::new() }
            }
            // Off until asked again: watching again would fail again.
            VoiceEvent::Failed(problem) => {
                self.notice = Some(super::Notice::Voice(problem));
                self.voice = VoiceState::default();
                vec![Effect::Voice(VoiceCall::Stop), Effect::Voice(VoiceCall::Hush)]
            }
            // Late reports after the voice turned off or moved on.
            _ => Vec::new(),
        }
    }

    /// Opens the microphone for the active conversation; a conversation
    /// the wake word started stays one.
    pub(super) fn listen(&mut self) -> Vec<Effect> {
        let draft = self.conversation().composer.text().trim_end().to_owned();
        let (woken, push) = (self.voice.woken, self.voice.push);
        self.voice = VoiceState { phase: VoicePhase::Listening, draft, woken, push, ..VoiceState::default() };
        vec![Effect::Voice(VoiceCall::Listen(self.preferences.voice_prefs()))]
    }

    /// The reply was all said: listen for the next words, unless left ⌘
    /// started this exchange (one message), which ends it.
    pub(super) fn after_reply(&mut self) -> Vec<Effect> {
        if self.voice.push == Push::No { self.listen() } else { self.stop_voice() }
    }

    /// Ends the conversation (or the watching); the microphone goes back to
    /// the wake word when it is on.
    pub(super) fn stop_voice(&mut self) -> Vec<Effect> {
        self.voice = VoiceState::default();
        let mut effects = vec![Effect::Voice(VoiceCall::Stop), Effect::Voice(VoiceCall::Hush)];
        effects.extend(self.start_watch());
        effects
    }

    /// Words heard: shown in the composer; a pause sends them.
    pub(super) fn heard(&mut self, text: &str, ended: bool, now: f64) -> Vec<Effect> {
        self.show_heard(text);
        if !ended || text.trim().is_empty() {
            return Vec::new();
        }
        self.send_heard(now)
    }

    /// What is heard goes in the composer, after the draft.
    pub(super) fn show_heard(&mut self, text: &str) {
        let draft = &self.voice.draft;
        let joined = match (draft.is_empty(), text.is_empty()) {
            (true, _) => text.to_owned(),
            (false, true) => draft.clone(),
            (false, false) => format!("{draft} {text}"),
        };
        self.conversation_mut().composer.set(joined);
    }

    /// Sends the composer as the user's words; the microphone closes while
    /// the agent works.
    pub(super) fn send_heard(&mut self, now: f64) -> Vec<Effect> {
        let mut effects = self.submit(now);
        if self.conversation().is_running() {
            self.voice.phase = VoicePhase::Waiting;
            self.voice.conversation = Some(self.active);
            self.voice.draft.clear();
            effects.push(Effect::Voice(VoiceCall::Stop));
        } else {
            // A command, or a prompt that could not go: keep listening,
            // after whatever the composer holds now.
            self.voice.draft = self.conversation().composer.text().trim_end().to_owned();
        }
        effects
    }

    /// The voice settings changed while it is on: fetch what they need and
    /// start listening again with them.
    pub(super) fn voice_settings_changed(&mut self) -> Vec<Effect> {
        if !self.voice.is_on() {
            return Vec::new();
        }
        let woken = self.voice.woken;
        self.voice = VoiceState { phase: VoicePhase::Preparing(0.0), woken, ..VoiceState::default() };
        vec![
            Effect::Voice(VoiceCall::Stop),
            Effect::Voice(VoiceCall::Hush),
            Effect::Voice(VoiceCall::Prepare(self.preferences.voice_prefs())),
        ]
    }
}

/// The notice for a voice problem.
pub(super) fn problem_text(problem: &VoiceProblem, strings: &superfik_i18n::Strings) -> String {
    use superfik_i18n::Text;
    match problem {
        VoiceProblem::NoMicrophone(_) => strings.t(Text::VoiceNoMicrophone),
        VoiceProblem::Download(why) | VoiceProblem::Model(why) => strings.t(Text::VoiceFailed(why)),
    }
}
