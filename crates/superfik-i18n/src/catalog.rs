use superfik_core::{Activity, AgentRole, AgentStatus, Command, ContextSlice, Effort, EngineKind, EngineProblem};

use crate::Text;

/// One language's strings. Every method is required, so a new key or
/// domain value fails to compile until each language translates it.
pub trait Catalog: Sync {
    fn text(&self, text: Text<'_>) -> String;

    /// A turn's status line; `elapsed` is already formatted (`3s`, `1m 20s`).
    fn activity(&self, activity: &Activity, elapsed: &str) -> String;

    fn today(&self) -> &'static str;
    fn yesterday(&self) -> &'static str;
    /// Monday = 0 … Sunday = 6.
    fn weekday(&self, index: usize) -> &'static str;
    /// A calendar date; `year` only when it is not the current one.
    fn date(&self, month: u32, day: u32, year: Option<i64>) -> String;

    fn effort(&self, effort: Effort) -> &'static str;
    /// What a command does, in a few words, under its name.
    fn command(&self, command: Command) -> &'static str;
    fn role(&self, role: AgentRole) -> &'static str;
    /// What a role's card says before it reports progress.
    fn idle_summary(&self, role: AgentRole) -> &'static str;
    /// What fills part of the context window; `None` for categories the
    /// engine named itself, which are shown as they came.
    fn context_slice(&self, slice: &ContextSlice) -> Option<&'static str>;
    /// A queued agent's card while earlier ones run.
    fn waiting_turn(&self) -> &'static str;
    fn status(&self, status: &AgentStatus) -> Option<&'static str>;
    /// A step's verb, from the English verb `superfik_core::Step` uses;
    /// `None` for tool names, which are shown as they are.
    fn step_verb(&self, verb: &str) -> Option<&'static str>;
    fn engine_problem(&self, problem: EngineProblem, engine: EngineKind) -> String;
}
