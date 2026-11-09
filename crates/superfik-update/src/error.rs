//! What can go wrong while updating, and how far an update has come.

/// Where an update stands, reported as it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stage {
    Checking,
    Starting,
    Downloading { done: u64, total: u64 },
    Verifying,
    Installing,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UpdateError {
    #[error("the update service could not be reached: {0}")]
    Unreachable(String),
    #[error("the update service refused: {0}")]
    Refused(String),
    /// The download's size or SHA-256 is not the manifest's.
    #[error("the download is damaged")]
    Corrupt,
    /// A bad signature on the archive, or on the app inside it.
    #[error("the update is not signed with Superfik's update key")]
    Forged,
    #[error("the update could not be installed: {0}")]
    Install(String),
    #[error("this install cannot update itself")]
    Unsupported,
}

impl UpdateError {
    pub(crate) fn install(error: impl std::fmt::Display) -> Self {
        Self::Install(error.to_string())
    }
}
