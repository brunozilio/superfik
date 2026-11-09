//! The notice pinned above the canvas. Kept as what happened, not as a
//! sentence, so it reads in whatever language the interface shows.

use superfik_core::{EngineKind, EngineProblem};
use superfik_i18n::{Strings, Text};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// A recognised engine problem (missing CLI, signed out, lost session).
    Engine(EngineProblem, EngineKind),
    /// Submitted without a repository.
    ChooseRepository,
    /// A branch switch while sessions run.
    BusySwitch,
    /// `/compact` with no reply to compact, or while a run is going.
    NothingToCompact,
    /// Writing in another member's shared session moved to a copy of ours
    /// (whose session it was).
    ContinuingShared(String),
    /// Someone (named) answered an ask this member handed over.
    Delegated {
        by: String,
        allowed: bool,
    },
    /// A memory went to the project's shared memory.
    MemoryShared,
    /// The session went to a team (named), or no team has that name.
    SharedWithTeam(String),
    NoSuchTeam(String),
    /// `/team` from a member who is not an owner or admin.
    TeamsAdminsOnly,
    /// Someone (named) commented on a session.
    Commented(String),
    /// `/comment` outside a started session of an organization's project.
    CommentNeedsOrganization,
    /// IT requires joining the organization before working.
    OrganizationRequired,
    /// The organization's policy kept a prompt from going out.
    Policy(super::PolicyRefusal),
    /// `/publish` alone: how to name what to publish.
    PublishHow,
    /// The connection to the server dropped; the app is reconnecting.
    Reconnecting,
    /// The server no longer takes this sign-in.
    ServerSignedOut,
    /// Type this code at GitHub to finish signing in.
    GitHubCode(String),
    /// Only owners and admins publish to the library.
    PublishNotAllowed,
    /// A skill or agent (named) went to the organization's library.
    Published(String),
    /// A member (named) handed an ask to the approvers, this one among them.
    ApprovalWaiting(String),
    /// Locating or cloning a GitHub repository (`owner/name`).
    Opening(String),
    /// Checking out a pull request's branch.
    CheckingOut(u64),
    /// Pushing the branch and opening its pull request.
    CreatingPullRequest,
    /// Fetching a pull request's diff and comments for review.
    LoadingPullRequest(u64),
    PublishingReview,
    ReviewPublished(u64),
    /// An agent's review arrived with this many comments to approve.
    AgentReviewReady(usize),
    /// A vault login found no sign-in form on the page.
    NoLoginForm,
    /// The page moved before a vault login reached it.
    LoginPageChanged,
    /// A sign-in was kept in this vault account.
    LoginSaved(String),
    /// A page's new passkey was kept in this vault account.
    PasskeySaved(String),
    /// A vault login was asked for on a page none is saved for.
    NoSavedLogin,
    /// A browser card was asked for where web pages cannot show yet
    /// (`Platform::pages`).
    NoWebPages,
    /// A prompt sent with no model offered (no AI account, nothing local).
    NoModels,
    /// The voice agent stopped (no microphone, a model that failed).
    Voice(superfik_voice::VoiceProblem),
    /// Text from elsewhere (git, the backend, the engine), shown as it came.
    Raw(String),
    /// Where a session from an earlier launch was left, as the model
    /// recapped it.
    Recap(String),
    /// `/btw` in a session with nothing said yet.
    NothingToAsk,
}

impl Notice {
    pub fn text(&self, strings: &Strings) -> String {
        match self {
            Notice::Engine(problem, engine) => strings.engine_problem(*problem, *engine),
            Notice::ChooseRepository => strings.t(Text::ChooseRepositoryToStart),
            Notice::BusySwitch => strings.t(Text::BusySwitch),
            Notice::NothingToCompact => strings.t(Text::NothingToCompact),
            Notice::ContinuingShared(owner) => strings.t(Text::ContinuingShared(owner)),
            Notice::Delegated { by, allowed: true } => strings.t(Text::DelegatedAllowed(by)),
            Notice::Delegated { by, allowed: false } => strings.t(Text::DelegatedDenied(by)),
            Notice::ApprovalWaiting(name) => strings.t(Text::ApprovalWaiting(name)),
            Notice::MemoryShared => strings.t(Text::MemoryShared),
            Notice::Policy(super::PolicyRefusal::Unpriced(model)) => strings.t(Text::PolicyUnpriced(model)),
            Notice::Policy(super::PolicyRefusal::Model(model)) => strings.t(Text::PolicyModel(model)),
            Notice::Policy(super::PolicyRefusal::Mode(mode)) => {
                let mode = strings.t(match mode {
                    superfik_core::PermissionMode::Ask => Text::PermissionAsk,
                    superfik_core::PermissionMode::AcceptEdits => Text::PermissionEdits,
                    superfik_core::PermissionMode::Plan => Text::PermissionPlan,
                    superfik_core::PermissionMode::Bypass => Text::PermissionBypass,
                });
                strings.t(Text::PolicyMode(&mode))
            }
            Notice::Policy(super::PolicyRefusal::Budget(dollars)) => strings.t(Text::PolicyBudget(*dollars as usize)),
            Notice::OrganizationRequired => strings.t(Text::OrganizationRequired),
            Notice::Commented(name) => strings.t(Text::Commented(name)),
            Notice::CommentNeedsOrganization => strings.t(Text::CommentNeedsOrganization),
            Notice::SharedWithTeam(team) => strings.t(Text::SharedWithTeam(team)),
            Notice::NoSuchTeam(team) => strings.t(Text::NoSuchTeam(team)),
            Notice::TeamsAdminsOnly => strings.t(Text::TeamsAdminsOnly),
            Notice::PublishHow => strings.t(Text::PublishHow),
            Notice::Reconnecting => strings.t(Text::Reconnecting),
            Notice::ServerSignedOut => strings.t(Text::ServerSignedOut),
            Notice::GitHubCode(code) => strings.t(Text::GitHubCode(code)),
            Notice::PublishNotAllowed => strings.t(Text::PublishNotAllowed),
            Notice::Published(name) => strings.t(Text::Published(name)),
            Notice::Opening(slug) => strings.t(Text::OpeningRepository(slug)),
            Notice::CheckingOut(number) => strings.t(Text::CheckingOutPullRequest(*number)),
            Notice::CreatingPullRequest => strings.t(Text::CreatingPullRequest),
            Notice::LoadingPullRequest(n) => strings.t(Text::LoadingPullRequest(*n)),
            Notice::PublishingReview => strings.t(Text::PublishingReview),
            Notice::ReviewPublished(n) => strings.t(Text::ReviewPublished(*n)),
            Notice::AgentReviewReady(n) => strings.t(Text::AgentReviewReady(*n)),
            Notice::NoLoginForm => strings.t(Text::NoLoginForm),
            Notice::LoginPageChanged => strings.t(Text::LoginPageChanged),
            Notice::LoginSaved(account) => strings.t(Text::LoginSaved(account)),
            Notice::PasskeySaved(account) => strings.t(Text::PasskeySaved(account)),
            Notice::NoSavedLogin => strings.t(Text::NoSavedLogin),
            Notice::NoWebPages => strings.t(Text::NoWebPages),
            Notice::NoModels => strings.t(Text::NoModels),
            Notice::Voice(problem) => super::voice::problem_text(problem, strings),
            Notice::Raw(text) => text.clone(),
            Notice::Recap(text) => strings.t(Text::Recap(text)),
            Notice::NothingToAsk => strings.t(Text::NothingToAsk),
        }
    }
}

#[cfg(test)]
impl super::Session {
    /// The notice as the interface shows it.
    pub fn notice_text(&self) -> Option<String> {
        self.notice.as_ref().map(|n| n.text(&self.strings()))
    }
}

#[cfg(test)]
mod tests {
    use superfik_i18n::Language;

    use super::*;

    #[test]
    fn notices_read_in_the_chosen_language_and_raw_text_stays() {
        let en = Strings::new(Language::English);
        let pt = Strings::new(Language::Portuguese);
        assert_eq!(Notice::BusySwitch.text(&en), "Wait for the running sessions to finish before switching branches.");
        assert!(Notice::BusySwitch.text(&pt).starts_with("Espere"));
        assert_eq!(Notice::Opening("acme/new".into()).text(&pt), "Abrindo acme/new…");
        let engine = Notice::Engine(EngineProblem::NotLoggedIn, EngineKind::Native);
        assert_eq!(engine.text(&en), EngineProblem::NotLoggedIn.message(EngineKind::Native));
        assert_eq!(Notice::Raw("Overloaded".into()).text(&pt), "Overloaded");
    }
}
