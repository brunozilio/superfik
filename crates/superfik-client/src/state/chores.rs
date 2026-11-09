//! Side calls about a conversation, apart from its runs: the model names
//! it after the first prompt, guesses the next prompt after each reply,
//! recaps it for a user coming back and answers `/btw` questions. Each is a
//! short run of its own (`SessionCommand::is_chore`), several at once,
//! that never touches the transcript nor waits for a prompt or a
//! measurement.

use superfik_core::{ChoreAnswer, EngineEvent, PromptRequest, RunId, SessionCommand, command};
use superfik_protocol::ClientCommand;

use super::upkeep::Upkeep;
use super::{Effect, Notice, Session};

/// What a conversation's side calls are doing and what they answered.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chores {
    /// The calls in flight.
    pub running: Vec<Upkeep>,
    /// What the user would likely type next, while the composer is empty.
    pub suggestion: Option<String>,
    /// The title cut from the first prompt, until the model's replaces it;
    /// a title the user changed in between stays.
    pub guessed_title: Option<String>,
    /// Recapped already since the app started: once is enough.
    pub recapped: bool,
    /// The first prompt, until its run starts and a title is asked for.
    pub title_from: Option<String>,
}

impl Chores {
    pub(super) fn owns(&self, run: RunId) -> bool {
        self.running.iter().any(|chore| chore.run == run)
    }
}

impl Session {
    /// Starts side call `command` on conversation `index`, `prompt` being
    /// what it is about (the first prompt, a question). Title needs no
    /// engine session; the others read it.
    pub(super) fn start_chore(&mut self, index: usize, command: SessionCommand, prompt: String) -> Vec<Effect> {
        let Some(conversation) = self.conversations.get(index) else { return Vec::new() };
        // A title reads only the prompt: the session is not saved yet while
        // its first run goes on.
        let resume = conversation.engine_session.clone().filter(|_| command != SessionCommand::Title);
        if command != SessionCommand::Title && resume.is_none() {
            return Vec::new();
        }
        let Some(request) = self.session_request(index, command, prompt, resume) else { return Vec::new() };
        let run = RunId::new();
        self.conversations[index].chores.running.push(Upkeep { run, command });
        vec![Effect::Command(Box::new(ClientCommand::SubmitPrompt { run, request }))]
    }

    /// The request for a session command on conversation `index`, `None`
    /// before a workspace and its models are known.
    pub(super) fn session_request(
        &self,
        index: usize,
        command: SessionCommand,
        prompt: String,
        resume: Option<superfik_core::SessionId>,
    ) -> Option<PromptRequest> {
        let (root, conversation) = (self.root.clone()?, self.conversations.get(index)?);
        if self.models.is_empty() {
            return None;
        }
        let mut request = PromptRequest::plain(root, prompt, self.model_of(index).clone());
        request.workspace = self.workspace_id;
        request.effort = conversation.effort;
        request.resume = resume;
        request.command = Some(command);
        Some(request)
    }

    /// Folds an event of one of conversation `index`'s side calls into it.
    /// Its failures stay quiet, but for a question the user asked.
    pub(super) fn chore_event(&mut self, index: usize, run: RunId, event: &EngineEvent) -> Vec<Effect> {
        let c = &mut self.conversations[index];
        let command = c.chores.running.iter().find(|chore| chore.run == run).map(|chore| chore.command);
        match event {
            EngineEvent::Chore(ChoreAnswer::Title(title)) => {
                if c.title.is_some() && c.title == c.chores.guessed_title {
                    c.title = Some(title.clone());
                }
                c.chores.guessed_title = None;
            }
            EngineEvent::Chore(ChoreAnswer::Suggestion(text)) if c.composer.text().is_empty() && !c.is_running() => {
                c.chores.suggestion = Some(text.clone());
            }
            EngineEvent::Chore(ChoreAnswer::Recap(text)) => self.notice = Some(Notice::Recap(text.clone())),
            EngineEvent::Chore(ChoreAnswer::Side(answer)) => self.notice = Some(Notice::Raw(answer.clone())),
            EngineEvent::Failed(message) if command == Some(SessionCommand::Side) => {
                self.notice = Some(Notice::Raw(message.clone()));
            }
            _ => {}
        }
        if event.is_terminal() {
            self.conversations[index].chores.running.retain(|chore| chore.run != run);
        }
        Vec::new()
    }

    /// The first prompt's run started: ask the model to name the session.
    pub(super) fn ask_title(&mut self, index: usize) -> Vec<Effect> {
        match self.conversations[index].chores.title_from.take() {
            Some(prompt) => self.start_chore(index, SessionCommand::Title, prompt),
            None => Vec::new(),
        }
    }

    /// After a reply: guess what the user types next. Not while the voice
    /// speaks for them, nor once they started typing.
    pub(super) fn suggest_next(&mut self, index: usize) -> Vec<Effect> {
        let c = &self.conversations[index];
        if self.voice.is_on() || !c.composer.text().is_empty() {
            return Vec::new();
        }
        self.start_chore(index, SessionCommand::Suggest, String::new())
    }

    /// The suggestion the composer shows (in grey, Tab takes it): only
    /// while it is empty and nothing runs.
    pub fn suggestion(&self) -> Option<&str> {
        let c = self.conversation();
        if !c.composer.text().is_empty() || c.is_running() || self.renaming.is_some() {
            return None;
        }
        c.chores.suggestion.as_deref()
    }

    /// Tab on an empty composer: the suggestion becomes its text.
    pub(super) fn accept_suggestion(&mut self) -> Vec<Effect> {
        let Some(text) = self.suggestion().map(str::to_owned) else { return Vec::new() };
        let c = self.conversation_mut();
        c.composer.insert(&text);
        c.chores.suggestion = None;
        Vec::new()
    }

    /// A conversation from an earlier launch shown again: say where it was
    /// left, once.
    pub(super) fn recap_on_return(&mut self, index: usize) -> Vec<Effect> {
        let c = &self.conversations[index];
        if c.chores.recapped || c.turns.is_empty() || c.is_running() || c.shared_by.is_some() {
            return Vec::new();
        }
        self.conversations[index].chores.recapped = true;
        self.start_chore(index, SessionCommand::Recap, String::new())
    }

    /// `/btw <question>`: answered beside the run, from what the session
    /// already holds; the run is not interrupted.
    pub(super) fn run_side_question(&mut self) -> Option<Vec<Effect>> {
        let question = command::argument(self.conversation().composer.text(), "btw")?.to_owned();
        self.conversation_mut().composer.take();
        let index = self.active_index();
        if self.conversations[index].engine_session.is_none() {
            self.notice = Some(Notice::NothingToAsk);
            return Some(Vec::new());
        }
        Some(self.start_chore(index, SessionCommand::Side, question))
    }
}
