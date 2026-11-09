//! Messages a backend sends to its client.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use superfik_core::Principal;
use superfik_core::access::Colleague;
use superfik_core::autofill::{Candidate, LoginFill};
use superfik_core::{
    BrowserId, Connection, CustomAgent, EngineEvent, EngineInfo, GitHubRepository, Memory, MemoryId, ModelOption,
    PluginId, PluginSummary, PullRequest, PullRequestDetail, PullRequestDraft, Repository, ReviewCommentDraft, RunId,
    SessionRecord, Skill, WorkspaceSnapshot,
};

use crate::carried::{LinkState, MemberUsage, SharedSession, Viewer};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ServerEvent {
    /// The server speaks the client's protocol and knows it as `principal`.
    Welcome {
        version: u32,
        principal: Principal,
    },
    /// The server's active users.
    Members(Vec<Colleague>),
    /// The first-access code an admin just made for `name` (to them
    /// only, once: the server keeps its hash alone).
    FirstAccessCode {
        user: superfik_core::UserId,
        name: String,
        code: String,
    },
    /// How the server is reached and whether it has a Resend key.
    ServerSettings(crate::carried::ServerSettings),
    /// Progress of a run started with `SubmitPrompt`.
    Run {
        run: RunId,
        event: EngineEvent,
    },
    Models(Vec<ModelOption>),
    /// Every engine the picker should show, with availability. Sent after
    /// `Models` in reply to `ListModels`.
    Engines(Vec<EngineInfo>),
    Workspace(WorkspaceSnapshot),
    /// A repository described by `InspectRepository`.
    Repository(Repository),
    /// The signed-in GitHub account's repositories; `signed_in` is false
    /// when `gh` is missing or signed out (the list is then empty).
    GitHubRepositories {
        signed_in: bool,
        repositories: Vec<GitHubRepository>,
    },
    /// This user's settings as last saved (`None`: never saved).
    Settings {
        settings: Option<serde_json::Value>,
    },
    /// Type `code` at `url` (GitHub) to finish `SignInToGitHub`.
    GitHubCode {
        code: String,
        url: String,
    },
    /// Who this member is on GitHub now (`None`: signed out).
    GitHubSignedIn {
        login: Option<String>,
    },
    /// The client's file `from` (`Upload`) is kept at `path` on the server.
    Uploaded {
        from: PathBuf,
        path: PathBuf,
    },
    /// `slug` is checked out at `path` (found or freshly cloned).
    RepositoryLocated {
        slug: String,
        path: PathBuf,
    },
    /// Open pull requests of the workspace repository, from `ListPullRequests`.
    PullRequests(Vec<PullRequest>),
    /// The pull request `CreatePullRequest` opened.
    PullRequestCreated(PullRequest),
    /// A title and body the agent proposed (a `PullRequestDraft` handoff),
    /// sent before the run's terminal event.
    PullRequestProposed(PullRequestDraft),
    /// What `LoadPullRequest` found.
    PullRequestLoaded(Box<PullRequestDetail>),
    /// An agent's review (a `Review` handoff), sent before the run's
    /// terminal event: its comments are drafts to approve.
    ReviewDrafted {
        number: u64,
        summary: String,
        comments: Vec<ReviewCommentDraft>,
    },
    /// `SubmitReview` went through.
    ReviewSubmitted {
        number: u64,
    },
    /// `ResolveThread` went through.
    ThreadResolved {
        thread: String,
        resolved: bool,
    },
    Skills(Vec<Skill>),
    Agents(Vec<CustomAgent>),
    /// The whole memory of the project at `path`: after `LoadMemory`,
    /// `EditMemory`, or a run that edited it (sent before the run's
    /// terminal event). `learned` are the ids just added or revised.
    Memory {
        path: PathBuf,
        memories: Vec<Memory>,
        learned: Vec<MemoryId>,
    },
    /// Every note of the project at `path`: after `LoadNotes`, `EditNotes`
    /// or an agent's notes tool. `by` is the run whose agent made the
    /// change (its session links what it `created`); `refused` are the
    /// notes an edit could not change (a stale revision, a missing item).
    Notes {
        path: PathBuf,
        notes: Vec<superfik_core::note::Note>,
        #[serde(default)]
        by: Option<RunId>,
        #[serde(default)]
        created: Vec<superfik_core::note::NoteId>,
        #[serde(default)]
        refused: Vec<superfik_core::note::NoteId>,
    },
    /// The routines of the project at `path` and their reports: after
    /// `LoadRoutines`, `EditRoutines`, and as each firing starts and ends.
    Routines {
        path: PathBuf,
        book: superfik_core::routine::RoutineBook,
    },
    /// A routine's webhook, after `RevealWebhook`: it is called with a
    /// `POST` to `/hooks/<hook>` on the server, the token as a bearer.
    RoutineWebhook {
        path: PathBuf,
        routine: superfik_core::routine::RoutineId,
        hook: superfik_core::routine::WebhookId,
        token: superfik_core::routine::WebhookToken,
    },
    /// One channel account: its link (a QR to scan while pairing) and the
    /// replies waiting for approval. Whenever either changes.
    Channel {
        connection: superfik_core::ConnectionId,
        status: superfik_core::channel::LinkStatus,
        drafts: Vec<superfik_core::channel::Draft>,
    },
    /// What `query` activates in the memory of the project at `path`,
    /// strongest first (memories it misses are left out).
    MemorySearch {
        path: PathBuf,
        query: String,
        scores: Vec<(MemoryId, f32)>,
    },
    /// The sessions kept for the project at `path` (after `LoadSessions`).
    Sessions {
        path: PathBuf,
        sessions: Vec<SessionRecord>,
    },
    /// Sessions of `project` other members shared with this one (an
    /// organization's server: after `LoadSessions`, and whenever one of
    /// them changes). Always the whole list.
    SharedSessions {
        project: superfik_core::project::ProjectRef,
        sessions: Vec<SharedSession>,
    },
    /// Everything shared with `project` and the organization (after
    /// `LoadSharedMemory`, and to everyone whenever it changes).
    SharedMemory {
        project: superfik_core::project::ProjectRef,
        memories: Vec<superfik_core::memory::shared::SharedMemory>,
    },
    /// The organization's policy (after `GetPolicy`, and to everyone when
    /// an admin changes it).
    Policy(superfik_core::policy::Policy),
    /// What this member spent on models this month (after `GetPolicy` and
    /// every `ReportUsage`).
    Spent {
        month: String,
        usd: f64,
    },
    /// Every member's spending this month (after `ListUsage`).
    Usage(Vec<MemberUsage>),
    /// Every comment on `session` (after `LoadComments`, and to everyone
    /// who can see the session when one is added).
    Comments {
        session: superfik_core::ConversationId,
        comments: Vec<superfik_core::comments::Comment>,
    },
    /// The organization's teams (after `ListTeams`, and to everyone when
    /// they change).
    Teams(Vec<superfik_core::sharing::Team>),
    /// Who has which session on screen, to everyone whenever it changes.
    Presence(Vec<Viewer>),
    /// The organization's library (after `ListLibrary`, and to everyone
    /// whenever it changes).
    Library(Vec<superfik_core::library::LibraryItem>),
    /// This member's own skill or agent, read to publish it (after
    /// `ReadLibraryItem`).
    LibraryItemRead(superfik_core::library::LibraryItem),
    /// The asks waiting for an approver, to an approver (after
    /// `ListDelegated`, and whenever one is handed over or answered).
    Delegated(Vec<superfik_core::delegation::DelegatedAsk>),
    /// Someone answered the ask `ask` of run `run` this member handed over.
    DelegatedAnswered {
        run: RunId,
        ask: superfik_core::AskId,
        decision: superfik_core::Decision,
        by: String,
    },
    /// Every plugin (catalog and local, installed or not) and the
    /// connected accounts, after `ListPlugins` or any change to them.
    Plugins {
        plugins: Vec<PluginSummary>,
        connections: Vec<Connection>,
    },
    /// Open `url` in the browser to sign in to `plugin`.
    AuthorizeAt {
        plugin: PluginId,
        url: String,
    },
    /// Installing, connecting or signing in to `plugin` failed.
    PluginFailed {
        plugin: Option<PluginId>,
        message: String,
    },
    /// Model providers: the list, a browser sign-in to open, a failure.
    Providers(crate::ProviderEvent),
    /// The vault logins for the page at `url` in card `browser` (after
    /// `FindLogins`).
    LoginCandidates {
        browser: BrowserId,
        url: String,
        candidates: Vec<Candidate>,
    },
    /// What `FillLogin` places on the page at `url`. The client hands it
    /// to the page and keeps it nowhere.
    LoginSecret {
        browser: BrowserId,
        url: String,
        fill: LoginFill,
    },
    /// Finding or opening a login for card `browser` failed.
    LoginFailed {
        browser: BrowserId,
        message: String,
    },
    /// `SaveLogin` kept the login in vault account `account`.
    LoginSaved {
        browser: BrowserId,
        account: String,
    },
    /// The vault passkeys for card `browser`'s request for `rp_id`
    /// (after `FindPasskeys`), without their keys.
    PasskeyCandidates {
        browser: BrowserId,
        rp_id: String,
        passkeys: Vec<superfik_core::passkey::StoredPasskey>,
    },
    /// What `SignPasskey` answers the page with.
    PasskeySigned {
        browser: BrowserId,
        assertion: superfik_core::passkey::Assertion,
    },
    /// What `CreatePasskey` answers the page with.
    PasskeyCreated {
        browser: BrowserId,
        attestation: superfik_core::passkey::Attestation,
    },
    /// Finding, signing with or making a passkey for card `browser` failed.
    PasskeyFailed {
        browser: BrowserId,
        message: String,
    },
    /// What card `browser`'s page on the server reported (after `Page`).
    Page {
        browser: BrowserId,
        report: superfik_core::page::PageReport,
    },
    /// What changed on a page on the server since its last frame.
    PageFrame(superfik_core::page::PageFrame),
    /// A command could not be carried out.
    Error {
        message: String,
    },
    /// What became of the client's link to its server. The client's own
    /// transport says it (a server never sends it): it reconnects on its
    /// own (ADR 0010), resending what was waiting.
    Link(LinkState),
}

#[cfg(test)]
#[path = "event_tests.rs"]
mod tests;
