//! Reviewing a pull request: the comments on its diff, where they came
//! from and whether they are published yet, and the verdict a review ends
//! with.

use serde::{Deserialize, Serialize};

use crate::diff::FileDiff;
use crate::repository::PullRequest;

/// Which side of a diff line a comment is anchored to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommentSide {
    Old,
    New,
}

impl CommentSide {
    /// GitHub's name for the side.
    pub fn github(self) -> &'static str {
        match self {
            Self::Old => "LEFT",
            Self::New => "RIGHT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommentOrigin {
    User,
    Agent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommentState {
    /// Written here, not on GitHub yet.
    Draft,
    Published,
    Resolved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewComment {
    /// Local identity; published comments carry GitHub's thread id in `thread`.
    pub id: u64,
    pub path: String,
    pub line: u32,
    pub side: CommentSide,
    pub body: String,
    /// GitHub login, or empty for drafts.
    pub author: String,
    pub origin: CommentOrigin,
    pub state: CommentState,
    /// GitHub's review thread node id for published comments.
    #[serde(default)]
    pub thread: Option<String>,
}

impl ReviewComment {
    pub fn is_draft(&self) -> bool {
        self.state == CommentState::Draft
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReviewVerdict {
    Approve,
    RequestChanges,
    Comment,
}

impl ReviewVerdict {
    /// GitHub's event name.
    pub fn github(self) -> &'static str {
        match self {
            Self::Approve => "APPROVE",
            Self::RequestChanges => "REQUEST_CHANGES",
            Self::Comment => "COMMENT",
        }
    }
}

/// A comment as sent to GitHub inside a review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewCommentDraft {
    pub path: String,
    pub line: u32,
    pub side: CommentSide,
    pub body: String,
}

/// Everything the review screen shows for one pull request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestDetail {
    pub pull_request: PullRequest,
    /// Markdown.
    pub description: String,
    pub files: Vec<FileDiff>,
    /// Comments already on GitHub.
    pub comments: Vec<ReviewComment>,
}
