//! The agent's tools. Names, parameters and behaviour follow the tools
//! coding agents already know (`Read`, `Edit`, `Bash`…), so skills, agents
//! and the app's step labels work unchanged; descriptions are our own.

pub mod ask;
mod bash;
pub mod builtin_agents;
mod edit;
mod glob;
mod grep;
mod outside;
mod read;
pub mod skill;
pub mod structured;
pub mod subagent;
pub mod subagent_config;
pub mod task;
pub mod visual_guide;
mod write;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde_json::Value;

pub use bash::Bash;
pub use edit::Edit;
pub use glob::Glob;
pub use grep::Grep;
pub use read::Read;
pub use write::Write;

use crate::model::ToolSpec;

/// What a tool may change, which decides whether it needs asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// Only looks.
    Reads,
    /// Changes files.
    Edits,
    /// Runs commands or reaches out.
    Executes,
    /// Only looks, but outside the project (`Tool::reaches_outside`).
    ReadsOutside,
}

/// What a tool returns to the model.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Outcome {
    pub content: String,
    pub is_error: bool,
    pub images: Vec<crate::image::Image>,
}

impl Outcome {
    pub fn ok(content: impl Into<String>) -> Self {
        Self { content: content.into(), is_error: false, images: Vec::new() }
    }

    pub fn image(image: crate::image::Image) -> Self {
        Self { content: format!("Image ({})", image.media_type), is_error: false, images: vec![image] }
    }

    pub fn error(content: impl Into<String>) -> Self {
        Self { content: content.into(), is_error: true, images: Vec::new() }
    }
}

/// Where a run's tools work.
#[derive(Debug)]
pub struct Workspace {
    /// The directory relative paths start from.
    pub cwd: PathBuf,
    /// Files the agent has read this run: editing or overwriting one it
    /// has not read is refused, so it never edits blind.
    pub(crate) read: Arc<Mutex<HashSet<PathBuf>>>,
    /// Set when the run is cancelled; long tools stop on it.
    pub stop: Arc<AtomicBool>,
    /// The backend supplies credentials for this run only.
    pub credentials: superfik_core::credentials::RunCredentials,
    pub model: superfik_core::ModelOption,
    pub worker: Option<PathBuf>,
    pub prompt_context: Option<crate::prompt::Environment>,
    pub hooks: crate::hooks::Hooks,
    pub agent_name: String,
    pub session_id: String,
    pub auto_memory: bool,
    pub rules: Vec<crate::prompt::rules::Rule>,
    pub(crate) seen_rules: Arc<Mutex<HashSet<PathBuf>>>,
    /// Files and folders the user referenced: read without asking even
    /// outside the project.
    pub referenced: Vec<PathBuf>,
}

impl Workspace {
    pub fn new(cwd: impl Into<PathBuf>) -> Self {
        Self {
            cwd: cwd.into(),
            read: Arc::default(),
            stop: Arc::new(AtomicBool::new(false)),
            credentials: Default::default(),
            worker: None,
            prompt_context: None,
            hooks: Default::default(),
            agent_name: "main".into(),
            session_id: uuid::Uuid::new_v4().to_string(),
            auto_memory: true,
            rules: Vec::new(),
            seen_rules: Arc::default(),
            referenced: Vec::new(),
            model: superfik_core::ModelOption::new(superfik_core::EngineKind::Native, "unknown", "Unknown"),
        }
    }

    pub fn for_request(request: &superfik_core::PromptRequest) -> Self {
        Self {
            credentials: request.credentials.clone(),
            model: request.model.clone(),
            referenced: request.references.iter().map(|r| r.path.clone()).collect(),
            ..Self::new(&request.cwd)
        }
    }

    pub fn fork(&self, stop: Arc<AtomicBool>) -> Self {
        Self {
            cwd: self.cwd.clone(),
            read: self.read.clone(),
            stop,
            credentials: self.credentials.clone(),
            model: self.model.clone(),
            worker: self.worker.clone(),
            prompt_context: self.prompt_context.clone(),
            hooks: self.hooks.clone(),
            agent_name: self.agent_name.clone(),
            session_id: self.session_id.clone(),
            auto_memory: self.auto_memory,
            rules: self.rules.clone(),
            seen_rules: Arc::default(),
            referenced: self.referenced.clone(),
        }
    }

    pub fn rule_instructions(&self) -> String {
        let seen = self.seen_rules.lock().expect("project rules");
        self.rules
            .iter()
            .filter(|r| r.patterns.is_empty() || seen.contains(&r.path))
            .map(|r| format!("\n\n# Project rule: {}\n{}", r.path.display(), r.text))
            .collect::<Vec<_>>()
            .join("")
    }

    /// `path` made absolute against the working directory.
    pub fn resolve(&self, path: &str) -> PathBuf {
        let path = Path::new(path);
        if path.is_absolute() { path.to_path_buf() } else { self.cwd.join(path) }
    }

    pub fn mark_read(&self, path: &Path) {
        if let Ok(mut read) = self.read.lock() {
            read.insert(path.to_path_buf());
        }
    }

    pub fn has_read(&self, path: &Path) -> bool {
        self.read.lock().map(|read| read.contains(path)).unwrap_or(false)
    }
}

pub trait Tool: Send + Sync {
    fn spec(&self) -> ToolSpec;

    fn access(&self) -> Access;

    /// For a tool that reads: the first path this call would read outside
    /// the project (`Workspace::may_read`), which is then asked for.
    fn reaches_outside(&self, _input: &Value, _workspace: &Workspace) -> Option<PathBuf> {
        None
    }

    /// A few words for the step list ("src/main.rs", "cargo test").
    fn summary(&self, input: &Value) -> String;

    fn run(&self, input: &Value, workspace: &Workspace) -> Outcome;
}

/// The tools every run gets.
pub fn standard() -> Vec<Box<dyn Tool>> {
    vec![
        Box::new(Read),
        Box::new(Write),
        Box::new(Edit),
        Box::new(Glob),
        Box::new(Grep),
        Box::new(Bash),
        Box::new(ask::AskUserQuestion),
        Box::new(visual_guide::VisualGuide),
    ]
}

/// A string field of a tool's input.
pub(crate) fn field<'a>(input: &'a Value, name: &str) -> Option<&'a str> {
    input.get(name).and_then(Value::as_str)
}

/// A required string field, or the error to give the model.
pub(crate) fn required<'a>(input: &'a Value, name: &str) -> Result<&'a str, Outcome> {
    field(input, name).ok_or_else(|| Outcome::error(format!("Missing required parameter `{name}`.")))
}

/// Cuts `text` to at most `limit` characters, saying how much was left out.
pub(crate) fn clip(text: &str, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        None => text.to_owned(),
        Some((at, _)) => format!("{}\n… [{} more characters cut]", &text[..at], text[at..].chars().count()),
    }
}

/// A path as the model should see it: relative to the working directory
/// when it is inside it.
pub(crate) fn shown(path: &Path, workspace: &Workspace) -> String {
    path.strip_prefix(&workspace.cwd).unwrap_or(path).display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_paths_and_remembers_reads() {
        let workspace = Workspace::new("/repo");
        assert_eq!(workspace.resolve("src/a.rs"), PathBuf::from("/repo/src/a.rs"));
        assert_eq!(workspace.resolve("/etc/hosts"), PathBuf::from("/etc/hosts"));
        assert!(!workspace.has_read(Path::new("/repo/a")));
        workspace.mark_read(Path::new("/repo/a"));
        assert!(workspace.has_read(Path::new("/repo/a")));
    }

    #[test]
    fn clips_long_text() {
        assert_eq!(clip("abc", 5), "abc");
        assert_eq!(clip("abcdef", 3), "abc\n… [3 more characters cut]");
    }

    #[test]
    fn every_tool_has_a_distinct_name_and_an_object_schema() {
        let tools = standard();
        let names: HashSet<String> = tools.iter().map(|tool| tool.spec().name).collect();
        assert_eq!(names.len(), tools.len());
        for tool in tools {
            assert_eq!(tool.spec().schema["type"], "object", "{}", tool.spec().name);
        }
    }
}
