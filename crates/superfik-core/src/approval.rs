//! What a running agent asks the user: permission to use a tool, or answers
//! to multiple-choice questions. The run pauses until a [`Decision`] arrives.

use serde::{Deserialize, Serialize};

/// The engine's own id for one ask, echoed back with the decision.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AskId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentAsk {
    pub id: AskId,
    pub kind: AskKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AskKind {
    /// The agent wants to run `tool` on `subject` (a command, path, URL…).
    Permission {
        tool: String,
        subject: String,
        /// Whether the engine offered a rule to remember the approval.
        rememberable: bool,
    },
    /// The agent asks the user to pick among options, one or more questions.
    Questions(Vec<Question>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// A short tag (e.g. "Auth method").
    pub header: String,
    pub text: String,
    pub options: Vec<Choice>,
    pub multi: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub label: String,
    pub description: String,
}

/// The user's answer to an [`AgentAsk`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    Allow,
    /// Allow and save the engine's suggested rule in the project.
    AllowAlways,
    Deny,
    /// Picked option indices, one list per question, in question order.
    Answer(Vec<Vec<usize>>),
}

/// How much the agent may do without asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PermissionMode {
    /// Ask before every edit and command.
    Ask,
    /// Edits go through; commands and web access ask.
    #[default]
    AcceptEdits,
    /// Read-only planning.
    Plan,
    /// Never ask.
    Bypass,
}

impl PermissionMode {
    pub const ALL: [PermissionMode; 4] = [Self::Ask, Self::AcceptEdits, Self::Plan, Self::Bypass];

    /// Value understood by `claude --permission-mode`.
    pub const fn cli_value(self) -> &'static str {
        match self {
            Self::Ask => "default",
            Self::AcceptEdits => "acceptEdits",
            Self::Plan => "plan",
            Self::Bypass => "bypassPermissions",
        }
    }
}

impl Question {
    /// Labels picked by `indices`, joined the way engines expect them.
    pub fn answer_text(&self, indices: &[usize]) -> String {
        indices.iter().filter_map(|i| self.options.get(*i)).map(|c| c.label.as_str()).collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(multi: bool) -> Question {
        let choice = |label: &str| Choice { label: label.into(), description: String::new() };
        Question { header: "File".into(), text: "Which?".into(), options: vec![choice("a"), choice("b")], multi }
    }

    #[test]
    fn answer_text_joins_picked_labels_in_order() {
        assert_eq!(question(false).answer_text(&[1]), "b");
        assert_eq!(question(true).answer_text(&[0, 1]), "a, b");
        assert_eq!(question(true).answer_text(&[7]), "", "out of range is ignored");
    }

    #[test]
    fn modes_map_to_cli_values() {
        let values: Vec<_> = PermissionMode::ALL.iter().map(|m| m.cli_value()).collect();
        assert_eq!(values, ["default", "acceptEdits", "plan", "bypassPermissions"]);
        assert_eq!(PermissionMode::default(), PermissionMode::AcceptEdits);
    }
}
