//! Side effects requested by the reducer and executed by the app shell.

use std::path::PathBuf;

use superfik_core::SessionRecord;
use superfik_protocol::ClientCommand;
use superfik_sound::Cue;

#[derive(Debug, Clone)]
pub enum Effect {
    LoadBrowserProfiles,
    SaveBrowserProfiles {
        book: Box<superfik_core::browser_profiles::ProfileBook>,
        credential: Option<superfik_browser::profiles::SecretChange>,
    },
    /// Send a command to the backend.
    Command(Box<ClientCommand>),
    /// Ask the user to choose a repository folder.
    PickWorkspace,
    /// Ask the user to choose reference images.
    PickReferences,
    /// Send these files of this computer to the organization's server
    /// (`ClientCommand::Upload`), for the active conversation's runs.
    Upload(Vec<PathBuf>),
    /// Ask the user to choose a repository to attach to the conversation.
    PickRepository,
    /// Remember the workspace for the next launch.
    Persist,
    /// Keep a session of the workspace at `path` for the next launch
    /// (sent to the backend as `SaveSession`).
    KeepSession {
        path: PathBuf,
        project: Option<superfik_core::project::ProjectRef>,
        session: Box<SessionRecord>,
    },
    Sound(Cue),
    /// Open a web page in the browser (a plugin sign-in).
    OpenUrl(String),
    /// Ask the user to choose a plugin folder to install.
    PickPluginFolder,
    /// Read a browser's logins and put them in the open pages; answered by
    /// `Action::LoginsImported`.
    ImportLogins(superfik_browser::import::BrowserKind),
    /// Delete the cookies of every card's profile.
    ClearCookies,
    /// Put `text` on the system clipboard.
    CopyText(String),
    /// Ask the system to unlock the app (Touch ID); answered by
    /// `LockAction::Unlocked` or `Failed`.
    Unlock,
    /// Prepare the offered update, or restart into it; answered by
    /// `UpdateAction::Stage`, `Ready` or `Failed`.
    Update(super::UpdateCall),
    /// Sign in to a team's server and talk to it instead of this
    /// computer's; answered by `ServerAction::Joined`.
    JoinServer(super::JoinRequest),
    /// Sign out of the team's server and go back to this computer's;
    /// answered by `ServerAction::Left`.
    LeaveServer,
    /// Drive a browser card's page.
    Browser(superfik_browser::Call),
    /// Keep card `browser`'s last sign-in in vault account `account`; the
    /// shell holds its password and sends `ClientCommand::SaveLogin`.
    SaveLogin {
        browser: superfik_core::BrowserId,
        account: String,
    },
    /// Listen, speak or stop (the voice agent's device on this computer).
    Voice(superfik_voice::VoiceCall),
}

impl Effect {
    /// Whether running it opens a native modal dialog.
    pub fn is_dialog(&self) -> bool {
        matches!(self, Self::PickWorkspace | Self::PickReferences | Self::PickRepository | Self::PickPluginFolder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pickers_are_dialogs() {
        assert!(Effect::PickReferences.is_dialog());
        assert!(Effect::PickPluginFolder.is_dialog());
        assert!(!Effect::Persist.is_dialog());
    }
}
